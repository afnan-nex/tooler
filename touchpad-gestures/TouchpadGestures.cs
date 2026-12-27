using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace ToolerTouchpadGestures
{
    static class Program
    {
        // ============================================================
        //  Configuration (matched to my-omarchy/03-touchpad-settings)
        // ============================================================
        const int TAP_MAX_MS = 450;            // Max duration for 3- or 4-finger tap
        const int HOLD_3F_MS = 300;            // Stationary 3-finger hold -> Select All
        const double MOVE_DIV_3F = 12.0;       // Max X/Y drift (span / 12) for 3-finger tap/hold
        const double MOVE_DIV_4F = 10.0;       // Max X/Y drift (span / 10) for 4-finger tap
        const double SWIPE_DIV_3F = 7.0;       // Vertical travel (span / 7) for 3-finger swipe up/down
        const double HORIZ_YIELD_DIV_3F = 24.0; // Early horizontal travel (span / 24) yields to Windows Alt+Tab
        const int COOLDOWN_AFTER_GESTURE_MS = 120;

        static bool s_debug = false;
        static bool s_terminalAware = true;
        static Mutex s_singleInstance;
        static IntPtr s_hwnd = IntPtr.Zero;
        static IntPtr s_timerId = new IntPtr(1);
        static bool s_timerRunning = false;

        // Known terminal processes where Ctrl+Shift+C / Ctrl+Shift+V are safer than Ctrl+C / Ctrl+V
        static readonly HashSet<string> s_terminalProcesses = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "windowsterminal",
            "alacritty",
            "wezterm-gui",
            "mintty",
            "kitty",
            "tabby",
            "hyper",
            "warp",
            "rio",
            "foot",
            "conemu",
            "conemu64"
        };

        // Cached HID metadata per device handle
        sealed class ContactCaps
        {
            public ushort LinkCollection;
            public bool HasTipSwitch;
            public bool HasConfidence;
            public bool HasContactId;
            public bool HasX;
            public bool HasY;
            public int MinX;
            public int MaxX;
            public int MinY;
            public int MaxY;
        }

        sealed class DeviceInfo
        {
            public IntPtr PreparsedPtr;
            public HIDP_CAPS Caps;
            public bool HasContactCount;
            public ushort ContactCountLink;
            public List<ContactCaps> Contacts = new List<ContactCaps>();
            public int SpanX = 1000;
            public int SpanY = 1000;
        }

        struct ContactState
        {
            public int X;
            public int Y;
            public long LastSeenMs;
        }

        static readonly Dictionary<IntPtr, DeviceInfo> s_devices = new Dictionary<IntPtr, DeviceInfo>();
        static Dictionary<int, ContactState> s_activeContacts = new Dictionary<int, ContactState>();
        static Dictionary<int, ContactState> s_pendingFrameContacts = new Dictionary<int, ContactState>();
        static int s_frameRemaining = 0;
        static int s_frameReportedCount = 0;
        static int s_lastDebugFingerCount = -1;
        static long s_lastGestureFireMs = 0;

        // Gesture state machine
        static bool s_inTouch = false;
        static int s_maxFingers = 0;
        static long s_gestureStartMs = 0;
        static int s_trackContactId = -1;
        static int s_startX = 0;
        static int s_startY = 0;
        static int s_curSpanX = 1000;
        static int s_curSpanY = 1000;
        static bool s_moved3F = false;
        static bool s_moved4F = false;
        static bool s_h3Active = false;
        static bool s_h3Fired = false;
        static bool s_swipe3Fired = false;
        static long s_h3StartMs = 0;
        static int s_h3TrackId = -1;
        static int s_h3StartX = 0;
        static int s_h3StartY = 0;
        static bool s_sawFive = false;

        // ============================================================
        //  Win32 & HID P/Invoke
        // ============================================================
        const int WM_DESTROY = 0x0002;
        const int WM_INPUT = 0x00FF;
        const int WM_TIMER = 0x0113;

        const uint RID_INPUT = 0x10000003;
        const uint RIDI_PREPARSEDDATA = 0x20000005;
        const uint RIDI_DEVICENAME = 0x20000007;
        const uint RIM_TYPEHID = 2;
        const uint RIDEV_INPUTSINK = 0x00000100;

        const ushort USAGE_PAGE_GENERIC = 0x01;
        const ushort USAGE_X = 0x30;
        const ushort USAGE_Y = 0x31;

        const ushort USAGE_PAGE_DIGITIZER = 0x0D;
        const ushort USAGE_PRECISION_TOUCHPAD = 0x05;
        const ushort USAGE_TIP_SWITCH = 0x42;
        const ushort USAGE_CONFIDENCE = 0x47;
        const ushort USAGE_CONTACT_ID = 0x51;
        const ushort USAGE_CONTACT_COUNT = 0x54;

        const uint HIDP_INPUT = 0;
        const int HIDP_STATUS_SUCCESS = 0x00110000;

        const uint INPUT_KEYBOARD = 1;
        const uint KEYEVENTF_KEYUP = 0x0002;
        const ushort VK_SHIFT = 0x10;
        const ushort VK_CONTROL = 0x11;
        const ushort VK_MENU = 0x12;
        const ushort VK_A = 0x41;
        const ushort VK_C = 0x43;
        const ushort VK_V = 0x56;

        static readonly IntPtr HWND_MESSAGE = new IntPtr(-3);

        [UnmanagedFunctionPointer(CallingConvention.StdCall)]
        delegate IntPtr WndProcDelegate(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
        static WndProcDelegate s_wndProc;

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        struct WNDCLASSEX
        {
            public uint cbSize;
            public uint style;
            public WndProcDelegate lpfnWndProc;
            public int cbClsExtra;
            public int cbWndExtra;
            public IntPtr hInstance;
            public IntPtr hIcon;
            public IntPtr hCursor;
            public IntPtr hbrBackground;
            public string lpszMenuName;
            public string lpszClassName;
            public IntPtr hIconSm;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct MSG
        {
            public IntPtr hwnd;
            public uint message;
            public IntPtr wParam;
            public IntPtr lParam;
            public uint time;
            public int ptX;
            public int ptY;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct RAWINPUTDEVICE
        {
            public ushort usUsagePage;
            public ushort usUsage;
            public uint dwFlags;
            public IntPtr hwndTarget;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct RAWINPUTHEADER
        {
            public uint dwType;
            public uint dwSize;
            public IntPtr hDevice;
            public IntPtr wParam;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct RAWHID_HEADER
        {
            public uint dwSizeHid;
            public uint dwCount;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct HIDP_CAPS
        {
            public ushort Usage;
            public ushort UsagePage;
            public ushort InputReportByteLength;
            public ushort OutputReportByteLength;
            public ushort FeatureReportByteLength;
            [MarshalAs(UnmanagedType.ByValArray, SizeConst = 17)]
            public ushort[] Reserved;
            public ushort NumberLinkCollectionNodes;
            public ushort NumberInputButtonCaps;
            public ushort NumberInputValueCaps;
            public ushort NumberInputDataIndices;
            public ushort NumberOutputButtonCaps;
            public ushort NumberOutputValueCaps;
            public ushort NumberOutputDataIndices;
            public ushort NumberFeatureButtonCaps;
            public ushort NumberFeatureValueCaps;
            public ushort NumberFeatureDataIndices;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct HIDP_VALUE_CAPS
        {
            public ushort UsagePage;
            public byte ReportID;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsAlias;
            public ushort BitField;
            public ushort LinkCollection;
            public ushort LinkUsage;
            public ushort LinkUsagePage;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsStringRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsDesignatorRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsAbsolute;
            [MarshalAs(UnmanagedType.U1)]
            public bool HasNull;
            public byte Reserved;
            public ushort BitSize;
            public ushort ReportCount;
            [MarshalAs(UnmanagedType.ByValArray, SizeConst = 5)]
            public ushort[] Reserved2;
            public uint UnitsExp;
            public uint Units;
            public int LogicalMin;
            public int LogicalMax;
            public int PhysicalMin;
            public int PhysicalMax;
            // NotRange layout (also covers UsageMin at offset 0 of union)
            public ushort Usage;
            public ushort Reserved3;
            public ushort StringIndex;
            public ushort Reserved4;
            public ushort DesignatorIndex;
            public ushort Reserved5;
            public ushort DataIndex;
            public ushort Reserved6;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct HIDP_BUTTON_CAPS
        {
            public ushort UsagePage;
            public byte ReportID;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsAlias;
            public ushort BitField;
            public ushort LinkCollection;
            public ushort LinkUsage;
            public ushort LinkUsagePage;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsStringRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsDesignatorRange;
            [MarshalAs(UnmanagedType.U1)]
            public bool IsAbsolute;
            [MarshalAs(UnmanagedType.ByValArray, SizeConst = 10)]
            public uint[] Reserved;
            public ushort Usage;
            public ushort Reserved1;
            public ushort StringIndex;
            public ushort Reserved2;
            public ushort DesignatorIndex;
            public ushort Reserved3;
            public ushort DataIndex;
            public ushort Reserved4;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct INPUT
        {
            public uint type;
            public InputUnion U;
        }

        [StructLayout(LayoutKind.Explicit)]
        struct InputUnion
        {
            [FieldOffset(0)]
            public KEYBDINPUT ki;
            [FieldOffset(0)]
            public MOUSEINPUT mi;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct MOUSEINPUT
        {
            public int dx;
            public int dy;
            public uint mouseData;
            public uint dwFlags;
            public uint time;
            public IntPtr dwExtraInfo;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct KEYBDINPUT
        {
            public ushort wVk;
            public ushort wScan;
            public uint dwFlags;
            public uint time;
            public IntPtr dwExtraInfo;
        }

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern ushort RegisterClassEx(ref WNDCLASSEX lpwcx);

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern IntPtr CreateWindowEx(
            uint dwExStyle, string lpClassName, string lpWindowName, uint dwStyle,
            int x, int y, int nWidth, int nHeight,
            IntPtr hWndParent, IntPtr hMenu, IntPtr hInstance, IntPtr lpParam);

        [DllImport("user32.dll")]
        static extern IntPtr DefWindowProc(IntPtr hWnd, uint uMsg, IntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        static extern sbyte GetMessage(out MSG lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax);

        [DllImport("user32.dll")]
        static extern bool TranslateMessage(ref MSG lpMsg);

        [DllImport("user32.dll")]
        static extern IntPtr DispatchMessage(ref MSG lpMsg);

        [DllImport("user32.dll")]
        static extern void PostQuitMessage(int nExitCode);

        [DllImport("user32.dll")]
        static extern bool DestroyWindow(IntPtr hWnd);

        [DllImport("user32.dll", SetLastError = true)]
        static extern bool RegisterRawInputDevices(RAWINPUTDEVICE[] pRawInputDevices, uint uiNumDevices, uint cbSize);

        [DllImport("user32.dll", SetLastError = true)]
        static extern uint GetRawInputData(IntPtr hRawInput, uint uiCommand, IntPtr pData, ref uint pcbSize, uint cbSizeHeader);

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern uint GetRawInputDeviceInfo(IntPtr hDevice, uint uiCommand, IntPtr pData, ref uint pcbSize);

        [DllImport("user32.dll", SetLastError = true)]
        static extern IntPtr SetTimer(IntPtr hWnd, IntPtr nIDEvent, uint uElapse, IntPtr lpTimerFunc);

        [DllImport("user32.dll", SetLastError = true)]
        static extern bool KillTimer(IntPtr hWnd, IntPtr uIDEvent);

        [DllImport("user32.dll", SetLastError = true)]
        static extern uint SendInput(uint nInputs, INPUT[] pInputs, int cbSize);

        const int SW_MAXIMIZE = 3;
        const int SW_MINIMIZE = 6;

        [DllImport("user32.dll")]
        static extern IntPtr GetForegroundWindow();

        [DllImport("user32.dll")]
        static extern bool ShowWindowAsync(IntPtr hWnd, int nCmdShow);

        [DllImport("user32.dll")]
        static extern bool IsZoomed(IntPtr hWnd);

        [DllImport("user32.dll")]
        static extern bool IsIconic(IntPtr hWnd);

        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

        [DllImport("user32.dll")]
        static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

        [DllImport("user32.dll")]
        static extern short GetAsyncKeyState(int vKey);

        [DllImport("hid.dll", SetLastError = true)]
        static extern int HidP_GetCaps(IntPtr PreparsedData, out HIDP_CAPS Capabilities);

        [DllImport("hid.dll", SetLastError = true)]
        static extern int HidP_GetValueCaps(uint ReportType, [Out] HIDP_VALUE_CAPS[] ValueCaps, ref ushort ValueCapsLength, IntPtr PreparsedData);

        [DllImport("hid.dll", SetLastError = true)]
        static extern int HidP_GetButtonCaps(uint ReportType, [Out] HIDP_BUTTON_CAPS[] ButtonCaps, ref ushort ButtonCapsLength, IntPtr PreparsedData);

        [DllImport("hid.dll", SetLastError = true)]
        static extern int HidP_GetUsageValue(
            uint ReportType, ushort UsagePage, ushort LinkCollection, ushort Usage,
            out uint UsageValue, IntPtr PreparsedData, IntPtr Report, uint ReportLength);

        [DllImport("hid.dll", SetLastError = true)]
        static extern int HidP_GetUsages(
            uint ReportType, ushort UsagePage, ushort LinkCollection,
            [Out] ushort[] UsageList, ref uint UsageLength, IntPtr PreparsedData, IntPtr Report, uint ReportLength);

        [DllImport("kernel32.dll")]
        static extern IntPtr GetModuleHandle(string lpModuleName);

        [DllImport("kernel32.dll")]
        static extern ulong GetTickCount64();

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool AttachConsole(int dwProcessId);

        const int ATTACH_PARENT_PROCESS = -1;

        static void AttachParentConsoleIfRequested()
        {
            try
            {
                AttachConsole(ATTACH_PARENT_PROCESS);
            }
            catch { }
        }

        static long NowMs()
        {
            return (long)GetTickCount64();
        }

        // ============================================================
        //  Entry Point
        // ============================================================
        [STAThread]
        static int Main(string[] args)
        {
            bool wantsConsole = false;
            foreach (string arg in args)
            {
                if (arg.Equals("--debug", StringComparison.OrdinalIgnoreCase) || arg.Equals("-d", StringComparison.OrdinalIgnoreCase) ||
                    arg.Equals("--help", StringComparison.OrdinalIgnoreCase) || arg.Equals("-h", StringComparison.OrdinalIgnoreCase))
                {
                    wantsConsole = true;
                    break;
                }
            }
            if (wantsConsole)
                AttachParentConsoleIfRequested();

            foreach (string arg in args)
            {
                if (arg.Equals("--debug", StringComparison.OrdinalIgnoreCase) || arg.Equals("-d", StringComparison.OrdinalIgnoreCase))
                    s_debug = true;
                else if (arg.Equals("--no-terminal-mode", StringComparison.OrdinalIgnoreCase))
                    s_terminalAware = false;
                else if (arg.Equals("--help", StringComparison.OrdinalIgnoreCase) || arg.Equals("-h", StringComparison.OrdinalIgnoreCase))
                {
                    Console.WriteLine("Tooler Touchpad Gestures (Windows Precision TouchPad)");
                    Console.WriteLine("  3-finger tap         -> Copy (Ctrl+C, or Ctrl+Shift+C in terminals)");
                    Console.WriteLine("  4-finger tap         -> Paste (Ctrl+V, or Ctrl+Shift+V in terminals)");
                    Console.WriteLine("  3-finger hold 300ms  -> Select All (Ctrl+A)");
                    Console.WriteLine("  3-finger swipe up    -> Maximize active window");
                    Console.WriteLine("  3-finger swipe down  -> Minimize active window");
                    Console.WriteLine("  3-finger swipe L/R   -> Native Windows Switch apps (Alt+Tab)");
                    Console.WriteLine();
                    Console.WriteLine("Options:");
                    Console.WriteLine("  --debug, -d          Print live touchpad & gesture events");
                    Console.WriteLine("  --no-terminal-mode   Always send Ctrl+C / Ctrl+V even in terminals");
                    return 0;
                }
            }

            bool createdNew;
            s_singleInstance = new Mutex(true, @"Global\ToolerTouchpadGestures", out createdNew);
            if (!createdNew)
            {
                if (s_debug)
                    Console.WriteLine("[TouchpadGestures] Another instance is already running.");
                return 0;
            }

            try
            {
                Console.CancelKeyPress += (s, e) =>
                {
                    e.Cancel = true;
                    if (s_hwnd != IntPtr.Zero)
                        DestroyWindow(s_hwnd);
                };

                s_wndProc = WndProc;
                string className = "ToolerTouchpadGesturesMsgWin";
                WNDCLASSEX wc = new WNDCLASSEX
                {
                    cbSize = (uint)Marshal.SizeOf(typeof(WNDCLASSEX)),
                    lpfnWndProc = s_wndProc,
                    hInstance = GetModuleHandle(null),
                    lpszClassName = className
                };
                if (RegisterClassEx(ref wc) == 0)
                {
                    LogError("RegisterClassEx failed: " + Marshal.GetLastWin32Error());
                    return 1;
                }

                s_hwnd = CreateWindowEx(0, className, "ToolerTouchpadGestures", 0, 0, 0, 0, 0, HWND_MESSAGE, IntPtr.Zero, wc.hInstance, IntPtr.Zero);
                if (s_hwnd == IntPtr.Zero)
                {
                    LogError("CreateWindowEx failed: " + Marshal.GetLastWin32Error());
                    return 1;
                }

                RAWINPUTDEVICE[] rid = new RAWINPUTDEVICE[1];
                rid[0] = new RAWINPUTDEVICE
                {
                    usUsagePage = USAGE_PAGE_DIGITIZER,
                    usUsage = USAGE_PRECISION_TOUCHPAD,
                    dwFlags = RIDEV_INPUTSINK,
                    hwndTarget = s_hwnd
                };

                if (!RegisterRawInputDevices(rid, 1, (uint)Marshal.SizeOf(typeof(RAWINPUTDEVICE))))
                {
                    LogError("RegisterRawInputDevices failed: " + Marshal.GetLastWin32Error());
                    return 1;
                }

                if (s_debug)
                {
                    Console.WriteLine("=== Tooler Touchpad Gestures [DEBUG] ===");
                    Console.WriteLine("Listening for Precision TouchPad (UsagePage=0x0D, Usage=0x05)...");
                    Console.WriteLine("  3-finger tap         -> Copy   (" + (s_terminalAware ? "terminal-aware" : "Ctrl+C") + ")");
                    Console.WriteLine("  4-finger tap         -> Paste  (" + (s_terminalAware ? "terminal-aware" : "Ctrl+V") + ")");
                    Console.WriteLine("  3-finger hold 300ms  -> Select All (Ctrl+A)");
                    Console.WriteLine("  3-finger swipe up    -> Maximize active window");
                    Console.WriteLine("  3-finger swipe down  -> Minimize active window");
                    Console.WriteLine("  3-finger swipe L/R   -> Native Windows Switch apps (Alt+Tab)");
                    Console.WriteLine("Press Ctrl+C to exit.");
                    Console.WriteLine();
                }

                MSG msg;
                while (GetMessage(out msg, IntPtr.Zero, 0, 0) > 0)
                {
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }
                return 0;
            }
            finally
            {
                FreeDeviceCache();
                if (s_singleInstance != null)
                {
                    try { s_singleInstance.ReleaseMutex(); } catch { }
                    s_singleInstance.Dispose();
                }
            }
        }

        static void Log(string msg)
        {
            if (s_debug)
                Console.WriteLine("[" + DateTime.Now.ToString("HH:mm:ss.fff") + "] " + msg);
        }

        static void LogError(string msg)
        {
            Console.Error.WriteLine("[ERROR] " + msg);
        }

        static void FreeDeviceCache()
        {
            foreach (var kv in s_devices)
            {
                if (kv.Value.PreparsedPtr != IntPtr.Zero)
                {
                    Marshal.FreeHGlobal(kv.Value.PreparsedPtr);
                    kv.Value.PreparsedPtr = IntPtr.Zero;
                }
            }
            s_devices.Clear();
        }

        // ============================================================
        //  Window Proc
        // ============================================================
        static IntPtr WndProc(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam)
        {
            if (msg == WM_INPUT)
            {
                ProcessRawInput(lParam);
                return IntPtr.Zero;
            }
            if (msg == WM_TIMER && wParam == s_timerId)
            {
                OnHoldTimer();
                return IntPtr.Zero;
            }
            if (msg == WM_DESTROY)
            {
                StopHoldTimer();
                PostQuitMessage(0);
                return IntPtr.Zero;
            }
            return DefWindowProc(hWnd, msg, wParam, lParam);
        }

        static void StartHoldTimer()
        {
            if (!s_timerRunning && s_hwnd != IntPtr.Zero)
            {
                SetTimer(s_hwnd, s_timerId, 25, IntPtr.Zero);
                s_timerRunning = true;
            }
        }

        static void StopHoldTimer()
        {
            if (s_timerRunning && s_hwnd != IntPtr.Zero)
            {
                KillTimer(s_hwnd, s_timerId);
                s_timerRunning = false;
            }
        }

        static void OnHoldTimer()
        {
            long now = NowMs();
            if (!s_h3Active || s_h3Fired || s_moved3F || s_maxFingers != 3 || s_sawFive)
            {
                StopHoldTimer();
                return;
            }

            if ((now - s_h3StartMs) >= HOLD_3F_MS)
            {
                s_h3Fired = true;
                s_lastGestureFireMs = now;
                StopHoldTimer();
                Log("GESTURE -> 3-finger HOLD (" + (now - s_h3StartMs) + "ms) => Select All (Ctrl+A)");
                SendShortcut(VK_A, false);
            }
        }

        // ============================================================
        //  HID Descriptor Inspection
        // ============================================================
        static DeviceInfo GetOrLoadDevice(IntPtr hDevice)
        {
            DeviceInfo info;
            if (s_devices.TryGetValue(hDevice, out info))
                return info;

            uint size = 0;
            if (GetRawInputDeviceInfo(hDevice, RIDI_PREPARSEDDATA, IntPtr.Zero, ref size) != 0 || size == 0)
                return null;

            IntPtr ppPtr = Marshal.AllocHGlobal((int)size);
            if (GetRawInputDeviceInfo(hDevice, RIDI_PREPARSEDDATA, ppPtr, ref size) == uint.MaxValue)
            {
                Marshal.FreeHGlobal(ppPtr);
                return null;
            }

            HIDP_CAPS caps;
            if (HidP_GetCaps(ppPtr, out caps) != HIDP_STATUS_SUCCESS)
            {
                Marshal.FreeHGlobal(ppPtr);
                return null;
            }

            info = new DeviceInfo
            {
                PreparsedPtr = ppPtr,
                Caps = caps
            };

            Dictionary<ushort, ContactCaps> byLink = new Dictionary<ushort, ContactCaps>();

            ushort valLen = caps.NumberInputValueCaps;
            if (valLen > 0)
            {
                HIDP_VALUE_CAPS[] valCaps = new HIDP_VALUE_CAPS[valLen];
                if (HidP_GetValueCaps(HIDP_INPUT, valCaps, ref valLen, ppPtr) == HIDP_STATUS_SUCCESS)
                {
                    for (int i = 0; i < valLen; i++)
                    {
                        HIDP_VALUE_CAPS vc = valCaps[i];
                        if (vc.UsagePage == USAGE_PAGE_DIGITIZER && vc.Usage == USAGE_CONTACT_COUNT)
                        {
                            info.HasContactCount = true;
                            info.ContactCountLink = vc.LinkCollection;
                        }
                        else if (vc.UsagePage == USAGE_PAGE_DIGITIZER && vc.Usage == USAGE_CONTACT_ID)
                        {
                            ContactCaps cc = GetOrAddContact(byLink, vc.LinkCollection);
                            cc.HasContactId = true;
                        }
                        else if (vc.UsagePage == USAGE_PAGE_GENERIC && vc.Usage == USAGE_X)
                        {
                            ContactCaps cc = GetOrAddContact(byLink, vc.LinkCollection);
                            cc.HasX = true;
                            cc.MinX = vc.LogicalMin;
                            cc.MaxX = vc.LogicalMax;
                            int span = vc.LogicalMax - vc.LogicalMin;
                            if (span > 10) info.SpanX = span;
                        }
                        else if (vc.UsagePage == USAGE_PAGE_GENERIC && vc.Usage == USAGE_Y)
                        {
                            ContactCaps cc = GetOrAddContact(byLink, vc.LinkCollection);
                            cc.HasY = true;
                            cc.MinY = vc.LogicalMin;
                            cc.MaxY = vc.LogicalMax;
                            int span = vc.LogicalMax - vc.LogicalMin;
                            if (span > 10) info.SpanY = span;
                        }
                    }
                }
            }

            ushort btnLen = caps.NumberInputButtonCaps;
            if (btnLen > 0)
            {
                HIDP_BUTTON_CAPS[] btnCaps = new HIDP_BUTTON_CAPS[btnLen];
                if (HidP_GetButtonCaps(HIDP_INPUT, btnCaps, ref btnLen, ppPtr) == HIDP_STATUS_SUCCESS)
                {
                    for (int i = 0; i < btnLen; i++)
                    {
                        HIDP_BUTTON_CAPS bc = btnCaps[i];
                        if (bc.UsagePage == USAGE_PAGE_DIGITIZER && bc.Usage == USAGE_TIP_SWITCH)
                        {
                            ContactCaps cc = GetOrAddContact(byLink, bc.LinkCollection);
                            cc.HasTipSwitch = true;
                        }
                        else if (bc.UsagePage == USAGE_PAGE_DIGITIZER && bc.Usage == USAGE_CONFIDENCE)
                        {
                            ContactCaps cc = GetOrAddContact(byLink, bc.LinkCollection);
                            cc.HasConfidence = true;
                        }
                    }
                }
            }

            foreach (var kv in byLink)
            {
                if (kv.Value.HasTipSwitch || (kv.Value.HasX && kv.Value.HasY))
                    info.Contacts.Add(kv.Value);
            }

            s_devices[hDevice] = info;

            if (s_debug)
            {
                string devName = GetDeviceName(hDevice);
                Log(string.Format("Attached touchpad: {0} | contacts/report={1} | span={2}x{3} | hasCount={4}",
                    devName, info.Contacts.Count, info.SpanX, info.SpanY, info.HasContactCount));
            }

            return info;
        }

        static string GetDeviceName(IntPtr hDevice)
        {
            uint size = 0;
            GetRawInputDeviceInfo(hDevice, RIDI_DEVICENAME, IntPtr.Zero, ref size);
            if (size == 0) return "unknown";
            IntPtr buf = Marshal.AllocHGlobal((int)(size * 2));
            try
            {
                if (GetRawInputDeviceInfo(hDevice, RIDI_DEVICENAME, buf, ref size) == uint.MaxValue)
                    return "unknown";
                return Marshal.PtrToStringUni(buf) ?? "unknown";
            }
            finally
            {
                Marshal.FreeHGlobal(buf);
            }
        }

        static ContactCaps GetOrAddContact(Dictionary<ushort, ContactCaps> map, ushort link)
        {
            ContactCaps cc;
            if (!map.TryGetValue(link, out cc))
            {
                cc = new ContactCaps { LinkCollection = link };
                map[link] = cc;
            }
            return cc;
        }

        // ============================================================
        //  Raw Input Packet Parsing
        // ============================================================
        static void ProcessRawInput(IntPtr hRawInput)
        {
            uint headerSize = (uint)Marshal.SizeOf(typeof(RAWINPUTHEADER));
            uint dwSize = 0;
            if (GetRawInputData(hRawInput, RID_INPUT, IntPtr.Zero, ref dwSize, headerSize) != 0 || dwSize == 0)
                return;

            IntPtr buffer = Marshal.AllocHGlobal((int)dwSize);
            try
            {
                uint read = GetRawInputData(hRawInput, RID_INPUT, buffer, ref dwSize, headerSize);
                if (read == uint.MaxValue)
                    return;

                RAWINPUTHEADER header = (RAWINPUTHEADER)Marshal.PtrToStructure(buffer, typeof(RAWINPUTHEADER));
                if (header.dwType != RIM_TYPEHID)
                    return;

                DeviceInfo dev = GetOrLoadDevice(header.hDevice);
                if (dev == null || dev.Contacts.Count == 0)
                    return;

                IntPtr rawHidPtr = new IntPtr(buffer.ToInt64() + headerSize);
                RAWHID_HEADER hid = (RAWHID_HEADER)Marshal.PtrToStructure(rawHidPtr, typeof(RAWHID_HEADER));
                int rawDataOffset = Marshal.SizeOf(typeof(RAWHID_HEADER));
                long now = NowMs();

                for (uint r = 0; r < hid.dwCount; r++)
                {
                    IntPtr reportPtr = new IntPtr(rawHidPtr.ToInt64() + rawDataOffset + (r * hid.dwSizeHid));
                    ParseHidReport(dev, reportPtr, hid.dwSizeHid, now);
                }
            }
            finally
            {
                Marshal.FreeHGlobal(buffer);
            }
        }

        static void ParseHidReport(DeviceInfo dev, IntPtr reportPtr, uint reportLen, long now)
        {
            uint reportedCount = 0;
            bool gotCount = false;
            if (dev.HasContactCount)
            {
                if (HidP_GetUsageValue(HIDP_INPUT, USAGE_PAGE_DIGITIZER, dev.ContactCountLink, USAGE_CONTACT_COUNT,
                    out reportedCount, dev.PreparsedPtr, reportPtr, reportLen) == HIDP_STATUS_SUCCESS)
                {
                    gotCount = true;
                }
            }

            // First packet of a new multi-packet (or single-packet) HID frame
            if (gotCount && reportedCount > 0)
            {
                s_pendingFrameContacts.Clear();
                s_frameReportedCount = (int)reportedCount;
                s_frameRemaining = (int)reportedCount;
            }
            else if (gotCount && reportedCount == 0 && s_frameRemaining == 0)
            {
                // Explicit 0 contact count packet (all fingers lifted)
                s_pendingFrameContacts.Clear();
                s_activeContacts.Clear();
                s_frameReportedCount = 0;
                if (s_lastDebugFingerCount != 0)
                {
                    s_lastDebugFingerCount = 0;
                    Log("FRAME fingers=0 (reported=0)");
                }
                UpdateGestureState(0, dev, now);
                return;
            }

            for (int i = 0; i < dev.Contacts.Count; i++)
            {
                ContactCaps cc = dev.Contacts[i];
                bool tipDown = false;
                bool confident = true;

                if (cc.HasTipSwitch || cc.HasConfidence)
                {
                    uint usageLen = 8;
                    ushort[] usages = new ushort[usageLen];
                    if (HidP_GetUsages(HIDP_INPUT, USAGE_PAGE_DIGITIZER, cc.LinkCollection,
                        usages, ref usageLen, dev.PreparsedPtr, reportPtr, reportLen) == HIDP_STATUS_SUCCESS)
                    {
                        bool sawConfidence = false;
                        for (uint u = 0; u < usageLen; u++)
                        {
                            if (usages[u] == USAGE_TIP_SWITCH)
                                tipDown = true;
                            else if (usages[u] == USAGE_CONFIDENCE)
                                sawConfidence = true;
                        }
                        if (cc.HasConfidence && tipDown && !sawConfidence)
                        {
                            confident = false;
                            if (s_debug)
                                Log("Ignored low-confidence (palm) contact on link=" + cc.LinkCollection);
                        }
                    }
                }

                // Ignore lifted or unused slots so zeroed ContactID=0 entries never erase active fingers
                if (!tipDown || !confident)
                    continue;

                uint cidVal = (uint)i;
                if (cc.HasContactId)
                {
                    uint parsedCid;
                    if (HidP_GetUsageValue(HIDP_INPUT, USAGE_PAGE_DIGITIZER, cc.LinkCollection, USAGE_CONTACT_ID,
                        out parsedCid, dev.PreparsedPtr, reportPtr, reportLen) == HIDP_STATUS_SUCCESS)
                    {
                        cidVal = parsedCid;
                    }
                }

                uint xVal = 0, yVal = 0;
                bool hasXY = false;
                if (cc.HasX && cc.HasY)
                {
                    if (HidP_GetUsageValue(HIDP_INPUT, USAGE_PAGE_GENERIC, cc.LinkCollection, USAGE_X,
                            out xVal, dev.PreparsedPtr, reportPtr, reportLen) == HIDP_STATUS_SUCCESS &&
                        HidP_GetUsageValue(HIDP_INPUT, USAGE_PAGE_GENERIC, cc.LinkCollection, USAGE_Y,
                            out yVal, dev.PreparsedPtr, reportPtr, reportLen) == HIDP_STATUS_SUCCESS)
                    {
                        hasXY = true;
                    }
                }

                int id = (int)cidVal;
                int x = hasXY ? (int)xVal : 0;
                int y = hasXY ? (int)yVal : 0;
                s_pendingFrameContacts[id] = new ContactState
                {
                    X = x,
                    Y = y,
                    LastSeenMs = now
                };
            }

            if (s_frameRemaining > 0)
            {
                s_frameRemaining -= dev.Contacts.Count;
                if (s_frameRemaining > 0)
                    return; // Wait for continuation packet(s) of this same frame
                s_frameRemaining = 0;
            }

            // Atomically swap in this completed frame's active contacts
            var swap = s_activeContacts;
            s_activeContacts = s_pendingFrameContacts;
            s_pendingFrameContacts = swap;
            s_pendingFrameContacts.Clear();

            int count = s_activeContacts.Count;
            if (s_debug && count != s_lastDebugFingerCount)
            {
                s_lastDebugFingerCount = count;
                Log("FRAME fingers=" + count + " (reported=" + s_frameReportedCount + ")");
            }

            UpdateGestureState(count, dev, now);
        }

        // ============================================================
        //  Gesture State Machine
        // ============================================================
        static void UpdateGestureState(int fingerCount, DeviceInfo dev, long now)
        {
            s_curSpanX = dev.SpanX > 10 ? dev.SpanX : 1000;
            s_curSpanY = dev.SpanY > 10 ? dev.SpanY : 1000;

            if (fingerCount > 0 && !s_inTouch)
            {
                // Gesture began
                s_inTouch = true;
                s_maxFingers = fingerCount;
                s_gestureStartMs = now;
                s_moved3F = false;
                s_moved4F = false;
                s_h3Active = false;
                s_h3Fired = false;
                s_swipe3Fired = false;
                s_sawFive = (fingerCount >= 5);
                s_trackContactId = GetFirstContactId();
                if (s_trackContactId >= 0)
                {
                    ContactState st = s_activeContacts[s_trackContactId];
                    s_startX = st.X;
                    s_startY = st.Y;
                }
                Log("TOUCH START fingers=" + fingerCount);
            }
            else if (fingerCount > 0 && s_inTouch)
            {
                if (fingerCount > s_maxFingers)
                {
                    s_maxFingers = fingerCount;
                    Log("FINGERS UP -> max=" + s_maxFingers);
                }
                if (fingerCount >= 5)
                    s_sawFive = true;

                // Ensure we have a valid tracked contact
                if (s_trackContactId < 0 || !s_activeContacts.ContainsKey(s_trackContactId))
                {
                    s_trackContactId = GetFirstContactId();
                    if (s_trackContactId >= 0)
                    {
                        ContactState st = s_activeContacts[s_trackContactId];
                        s_startX = st.X;
                        s_startY = st.Y;
                    }
                }
                else
                {
                    ContactState st = s_activeContacts[s_trackContactId];
                    int dx = Math.Abs(st.X - s_startX);
                    int dy = Math.Abs(st.Y - s_startY);
                    if (!s_moved4F && (dx > (s_curSpanX / MOVE_DIV_4F) || dy > (s_curSpanY / MOVE_DIV_4F)))
                    {
                        s_moved4F = true;
                        Log("MOVE > 4F threshold (dx=" + dx + ", dy=" + dy + ")");
                    }
                }
            }

            // Dedicated 3-finger hold (300ms -> Select All) & vertical swipe (up=maximize, down=minimize);
            // horizontal swipe is handled natively by Windows (ThreeFingerLeft/Right = 1 -> Switch apps)
            if (fingerCount == 3 && s_maxFingers == 3 && !s_sawFive)
            {
                if (!s_h3Active)
                {
                    s_h3Active = true;
                    s_h3Fired = false;
                    s_swipe3Fired = false;
                    s_moved3F = false;
                    s_h3StartMs = now;
                    s_h3TrackId = GetFirstContactId();
                    if (s_h3TrackId >= 0)
                    {
                        ContactState st = s_activeContacts[s_h3TrackId];
                        s_h3StartX = st.X;
                        s_h3StartY = st.Y;
                    }
                    StartHoldTimer();
                }
                else if (!s_h3Fired && !s_swipe3Fired)
                {
                    if (s_h3TrackId < 0 || !s_activeContacts.ContainsKey(s_h3TrackId))
                    {
                        s_h3TrackId = GetFirstContactId();
                        if (s_h3TrackId >= 0)
                        {
                            ContactState st = s_activeContacts[s_h3TrackId];
                            s_h3StartX = st.X;
                            s_h3StartY = st.Y;
                        }
                    }
                    else
                    {
                        ContactState st = s_activeContacts[s_h3TrackId];
                        int signedDx = st.X - s_h3StartX;
                        int signedDy = st.Y - s_h3StartY;
                        int dx = Math.Abs(signedDx);
                        int dy = Math.Abs(signedDy);

                        if (!s_moved3F && (dx > (s_curSpanX / MOVE_DIV_3F) || dy > (s_curSpanY / MOVE_DIV_3F)))
                        {
                            s_moved3F = true;
                            StopHoldTimer();
                            Log("3F HOLD cancelled (moved dx=" + dx + ", dy=" + dy + ")");
                        }

                        if (dx > (s_curSpanX / HORIZ_YIELD_DIV_3F) && dx > (dy * 1.25))
                        {
                            // Yield immediately to Windows native Switch apps (Alt+Tab) so 300ms Ctrl+A
                            // or vertical swipe never fires and dismisses the Alt+Tab overlay
                            s_swipe3Fired = true;
                            s_moved3F = true;
                            StopHoldTimer();
                            Log("3F horizontal swipe -> yielded immediately to Windows Alt+Tab");
                        }
                        else if (dy > (s_curSpanY / SWIPE_DIV_3F) && dy > (dx * 1.6))
                        {
                            s_swipe3Fired = true;
                            s_moved3F = true;
                            s_lastGestureFireMs = now;
                            StopHoldTimer();
                            HandleThreeFingerSwipe(signedDy < 0);
                        }
                    }
                }
            }
            else if (s_h3Active)
            {
                s_h3Active = false;
                StopHoldTimer();
            }

            // All fingers lifted -> evaluate tap gestures
            if (fingerCount == 0 && s_inTouch)
            {
                long dur = now - s_gestureStartMs;
                bool inCooldown = (now - s_lastGestureFireMs) < COOLDOWN_AFTER_GESTURE_MS;
                Log("TOUCH END max=" + s_maxFingers + " dur=" + dur + "ms moved3F=" + s_moved3F + " moved4F=" + s_moved4F + " h3Fired=" + s_h3Fired + " swipe3=" + s_swipe3Fired);

                if (!inCooldown && !s_sawFive && !s_h3Fired && !s_swipe3Fired && dur <= TAP_MAX_MS)
                {
                    if (s_maxFingers == 3 && !s_moved3F && !s_moved4F)
                    {
                        s_lastGestureFireMs = now;
                        bool term = IsTerminalForeground();
                        Log("GESTURE -> 3-finger TAP (" + dur + "ms) => Copy (" + (term ? "Ctrl+Shift+C" : "Ctrl+C") + ")");
                        SendShortcut(VK_C, term);
                    }
                    else if (s_maxFingers == 4 && !s_moved4F)
                    {
                        s_lastGestureFireMs = now;
                        bool term = IsTerminalForeground();
                        Log("GESTURE -> 4-finger TAP (" + dur + "ms) => Paste (" + (term ? "Ctrl+Shift+V" : "Ctrl+V") + ")");
                        SendShortcut(VK_V, term);
                    }
                }

                s_inTouch = false;
                s_maxFingers = 0;
                s_trackContactId = -1;
                s_h3Active = false;
                s_h3Fired = false;
                s_swipe3Fired = false;
                s_moved3F = false;
                s_moved4F = false;
                s_sawFive = false;
                StopHoldTimer();
            }
        }

        static bool IsShellWindow(IntPtr hWnd)
        {
            StringBuilder sb = new StringBuilder(256);
            int len = GetClassName(hWnd, sb, sb.Capacity);
            if (len <= 0) return false;
            string cls = sb.ToString();
            return cls.Equals("Progman", StringComparison.OrdinalIgnoreCase) ||
                   cls.Equals("WorkerW", StringComparison.OrdinalIgnoreCase) ||
                   cls.Equals("Shell_TrayWnd", StringComparison.OrdinalIgnoreCase) ||
                   cls.Equals("Shell_SecondaryTrayWnd", StringComparison.OrdinalIgnoreCase) ||
                   cls.Equals("Windows.UI.Core.CoreWindow", StringComparison.OrdinalIgnoreCase);
        }

        static void HandleThreeFingerSwipe(bool isUp)
        {
            IntPtr fg = GetForegroundWindow();
            if (fg == IntPtr.Zero || IsShellWindow(fg) || IsIconic(fg))
            {
                Log("GESTURE -> 3-finger SWIPE " + (isUp ? "UP" : "DOWN") + " ignored (no eligible foreground window)");
                return;
            }

            if (isUp)
            {
                if (!IsZoomed(fg))
                {
                    Log("GESTURE -> 3-finger SWIPE UP => Maximize window");
                    ShowWindowAsync(fg, SW_MAXIMIZE);
                }
                else
                {
                    Log("GESTURE -> 3-finger SWIPE UP (already maximized)");
                }
            }
            else
            {
                Log("GESTURE -> 3-finger SWIPE DOWN => Minimize window");
                ShowWindowAsync(fg, SW_MINIMIZE);
            }
        }

        static int GetFirstContactId()
        {
            int best = int.MaxValue;
            foreach (int id in s_activeContacts.Keys)
            {
                if (id < best) best = id;
            }
            return best == int.MaxValue ? -1 : best;
        }

        // ============================================================
        //  Shortcut Sending & Terminal Detection
        // ============================================================
        static bool IsTerminalForeground()
        {
            if (!s_terminalAware) return false;
            try
            {
                IntPtr fg = GetForegroundWindow();
                if (fg == IntPtr.Zero) return false;
                uint pid;
                GetWindowThreadProcessId(fg, out pid);
                if (pid == 0) return false;
                using (Process p = Process.GetProcessById((int)pid))
                {
                    return s_terminalProcesses.Contains(p.ProcessName);
                }
            }
            catch
            {
                return false;
            }
        }

        static void SendShortcut(ushort keyVk, bool withShift)
        {
            // Release Alt/Shift if lingering so shortcuts fire cleanly
            if ((GetAsyncKeyState(VK_MENU) & 0x8000) != 0)
                SendSingleKey(VK_MENU, KEYEVENTF_KEYUP);
            if (!withShift && (GetAsyncKeyState(VK_SHIFT) & 0x8000) != 0)
                SendSingleKey(VK_SHIFT, KEYEVENTF_KEYUP);

            SendSingleKey(VK_CONTROL, 0);
            if (withShift)
                SendSingleKey(VK_SHIFT, 0);
            Thread.Sleep(12);

            SendSingleKey(keyVk, 0);
            Thread.Sleep(12);
            SendSingleKey(keyVk, KEYEVENTF_KEYUP);
            Thread.Sleep(10);

            if (withShift)
                SendSingleKey(VK_SHIFT, KEYEVENTF_KEYUP);
            SendSingleKey(VK_CONTROL, KEYEVENTF_KEYUP);
        }

        static void SendSingleKey(ushort vk, uint flags)
        {
            INPUT[] inp = new INPUT[1] { MakeKey(vk, flags) };
            SendInput(1, inp, Marshal.SizeOf(typeof(INPUT)));
        }

        static INPUT MakeKey(ushort vk, uint flags)
        {
            INPUT inp = new INPUT();
            inp.type = INPUT_KEYBOARD;
            inp.U.ki = new KEYBDINPUT
            {
                wVk = vk,
                wScan = 0,
                dwFlags = flags,
                time = 0,
                dwExtraInfo = IntPtr.Zero
            };
            return inp;
        }
    }
}
