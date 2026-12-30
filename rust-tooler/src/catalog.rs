use crate::exec::Action;

#[derive(Clone, Debug)]
pub struct ToolItem {
    pub name: &'static str,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub struct Category {
    pub col: usize,
    pub title: &'static str,
    pub items: Vec<ToolItem>,
}

#[derive(Clone, Debug)]
pub struct TweakItem {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub on: Action,
    pub off: Option<Action>,
}

#[derive(Clone, Debug)]
pub struct SettingItem {
    pub name: &'static str,
    pub action: Action,
}

pub fn apps_categories() -> Vec<Category> {
    vec![
        // Column 0
        Category {
            col: 0,
            title: "About AFNAN",
            items: vec![ToolItem {
                name: "Open Portfolio",
                action: Action::OpenUrl("https://afnan-nex.github.io/portfolio/"),
            }],
        },
        Category {
            col: 0,
            title: "Essential",
            items: vec![
                ToolItem {
                    name: "Chocolatey",
                    action: Action::Cmd("echo Installing Chocolatey... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))\" && echo. && echo Chocolatey installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Node.js LTS",
                    action: Action::Package { choco: "nodejs-lts", winget: "OpenJS.NodeJS.LTS" },
                },
                ToolItem {
                    name: "Scoop",
                    action: Action::Cmd("echo Installing Scoop... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"Write-Host 'Initializing...'; if (Get-Command scoop -ErrorAction SilentlyContinue) { Write-Host 'Scoop is already installed.'; scoop update } else { iex (irm get.scoop.sh) }; Write-Host 'Adding extras bucket...'; if (scoop bucket list | Select-String 'extras') { Write-Host 'WARN  extras bucket already exists.' } else { scoop bucket add extras }\" && echo. && echo Scoop installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "pnpm",
                    action: Action::Package { choco: "pnpm", winget: "pnpm.pnpm" },
                },
                ToolItem {
                    name: "Yarn",
                    action: Action::Cmd("echo Installing Yarn via npm... && npm install -g yarn && echo. && echo Yarn installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Bun",
                    action: Action::Package { choco: "bun", winget: "Oven-sh.Bun" },
                },
                ToolItem {
                    name: "Go",
                    action: Action::Package { choco: "golang", winget: "GoLang.Go" },
                },
                ToolItem {
                    name: "Deno",
                    action: Action::Package { choco: "deno", winget: "DenoLand.Deno" },
                },
            ],
        },
        // Column 1
        Category {
            col: 1,
            title: "Recommended Tools",
            items: vec![
                ToolItem { name: "Git", action: Action::Package { choco: "git", winget: "Git.Git" } },
                ToolItem { name: "Python", action: Action::Package { choco: "python", winget: "Python.Python.3.12" } },
                ToolItem { name: ".NET Runtime", action: Action::Package { choco: "dotnet", winget: "Microsoft.DotNet.DesktopRuntime.8" } },
                ToolItem { name: "FFmpeg", action: Action::Package { choco: "ffmpeg", winget: "Gyan.FFmpeg" } },
                ToolItem { name: "7-Zip", action: Action::Package { choco: "7zip", winget: "7zip.7zip" } },
                ToolItem { name: "PeaZip", action: Action::Package { choco: "peazip", winget: "GiorgioTani.PeaZip" } },
                ToolItem { name: "WinDirStat", action: Action::Package { choco: "windirstat", winget: "WinDirStat.WinDirStat" } },
                ToolItem { name: "yt-dlp", action: Action::Package { choco: "yt-dlp", winget: "yt-dlp.yt-dlp" } },
                ToolItem { name: "ngrok", action: Action::Package { choco: "ngrok", winget: "Ngrok.Ngrok" } },
                ToolItem {
                    name: "localtunnel",
                    action: Action::Cmd("echo Installing localtunnel via npm... use lt --port 3000 to run && npm install -g localtunnel && echo. && echo localtunnel installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem { name: "miniserve", action: Action::Package { choco: "miniserve", winget: "svenstaro.miniserve" } },
                ToolItem { name: "Edge WebView2 Runtime", action: Action::Package { choco: "webview2-runtime", winget: "Microsoft.EdgeWebView2Runtime" } },
            ],
        },
        Category {
            col: 1,
            title: "Other Apps",
            items: vec![
                ToolItem { name: "Fast Stone Image", action: Action::Package { choco: "faststone-image-viewer", winget: "FastStone.Viewer" } },
                ToolItem { name: "Vlc", action: Action::Package { choco: "vlc.install", winget: "VideoLAN.VLC" } },
                ToolItem { name: "MPC HC", action: Action::Package { choco: "mpc-hc-clsid2", winget: "clsid2.mpc-hc" } },
                ToolItem { name: "Only Office", action: Action::Package { choco: "onlyoffice-desktopeditors", winget: "ONLYOFFICE.DesktopEditors" } },
                ToolItem { name: "Kdenlive", action: Action::Package { choco: "kdenlive", winget: "KDE.Kdenlive" } },
                ToolItem { name: "HandBrake", action: Action::Package { choco: "handbrake", winget: "HandBrake.HandBrake" } },
                ToolItem { name: "IDM", action: Action::Package { choco: "internet-download-manager", winget: "Tonec.InternetDownloadManager" } },
                ToolItem { name: "Ghost Downloader", action: Action::Package { choco: "ghostdownloader", winget: "XiaoYouChR.GhostDownloader" } },
                ToolItem { name: "Virtual Box", action: Action::Package { choco: "virtualbox", winget: "Oracle.VirtualBox" } },
            ],
        },
        // Column 2
        Category {
            col: 2,
            title: "Run Scripts",
            items: vec![
                ToolItem {
                    name: "Chris Titus Tool",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm 'https://christitus.com/win' | iex\""),
                },
                ToolItem {
                    name: "Mass Grave",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://get.activated.win | iex\""),
                },
                ToolItem {
                    name: "Win11 Debloat",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm 'https://debloat.raphi.re/')))\""),
                },
                ToolItem {
                    name: "WinScript",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm 'https://winscript.cc/irm' | iex\""),
                },
                ToolItem {
                    name: "Coporton",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://coporton.com/ias | iex\""),
                },
                ToolItem {
                    name: "IDM Fixer",
                    action: Action::Cmd("curl.exe -L -O https://github.com/planetshine0000/vc-redist-latest/releases/download/v1.0.1/Download.exe && Download.exe"),
                },
                ToolItem {
                    name: "Sparkle",
                    action: Action::Cmd("powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://raw.githubusercontent.com/Parcoil/Sparkle/v2/get.ps1 | iex\""),
                },
                ToolItem {
                    name: "GHGrab (GitHub Grabber)",
                    action: Action::Cmd("echo === GHGrab === && npx --yes @ghgrab/ghgrab && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Tooler Setup",
                    action: Action::Cmd("echo Downloading Setup... && curl.exe -L --retry 3 --retry-delay 2 -o \"%TEMP%\\tooler.exe\" \"https://raw.githubusercontent.com/afnan-nex/tooler/main/cs-binary/tooler.exe\" && if exist \"%TEMP%\\tooler.exe\" ( \"%TEMP%\\tooler.exe\" ) else ( echo Download failed! ) && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "VPN",
                    action: Action::Cmd("echo === VPN === && openvpn >nul 2>&1 || choco upgrade openvpn -y --install-if-not-installed --no-desktop-shortcut && curl -L -o vpn-connector.py https://raw.githubusercontent.com/afnan-nex/vpn-connector/main/vpn-connector.py && python -m pip install requests pystray pillow && python vpn-connector.py && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Tor Link",
                    action: Action::Cmd("echo === TorLink === && npx --yes torlnk && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Tork",
                    action: Action::Cmd("echo Installing Tork...use tork to run && go install github.com/melqtx/tork/cmd/tork@latest && echo. && echo Tork installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "YTDLP Frontend",
                    action: Action::Cmd("echo Downloading and running YTDLP-Frontend... && curl -L -o \"%TEMP%\\YTDLP-Frontend.ps1\" https://raw.githubusercontent.com/afnan-nex/YTDLP-Frontend/main/YTDLP-Frontend.ps1 && powershell -NoProfile -ExecutionPolicy Bypass -File \"%TEMP%\\YTDLP-Frontend.ps1\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Yoinks",
                    action: Action::Cmd("echo === Yoinks === && npx --yes yoinks && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
            ],
        },
        Category {
            col: 2,
            title: "AI in PC",
            items: vec![
                ToolItem {
                    name: "Google Desktop App",
                    action: Action::OpenUrl("https://search.google/google-app/desktop/"),
                },
                ToolItem {
                    name: "LLM-Checker",
                    action: Action::Cmd("echo Running LLM-Checker Recommendation... && npx --yes llm-checker && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "LLMFit",
                    action: Action::Cmd("echo Installing LLMFit via Scoop... && scoop install llmfit -a && echo. && echo LLMFit installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Ollama",
                    action: Action::Cmd("echo Installing Ollama... && winget upgrade Ollama.Ollama --silent || winget install Ollama.Ollama --accept-package-agreements --accept-source-agreements --silent && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
            ],
        },
        // Column 3
        Category {
            col: 3,
            title: "System Tools",
            items: vec![
                ToolItem {
                    name: "WSL (Ubuntu)",
                    action: Action::Cmd("echo === Installing / Updating WSL ^& Ubuntu === && bcdedit.exe /set hypervisorlaunchtype auto >nul 2>&1 & powershell -NoProfile -ExecutionPolicy Bypass -Command \"dism.exe /online /enable-feature /featurename:VirtualMachinePlatform /all /norestart >$null 2>&1; dism.exe /online /enable-feature /featurename:Microsoft-Windows-Subsystem-Linux /all /norestart >$null 2>&1; wsl.exe --update --web-download; if ($LASTEXITCODE -ne 0) { wsl.exe --install --no-distribution --web-download }; wsl.exe --install -d Ubuntu --web-download; wsl.exe --status; wsl.exe -l -v\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Winget",
                    action: Action::PowerShellScript {
                        filename: "install_winget.ps1",
                        script: "Write-Host 'Checking if Winget is already installed...'\nif (Get-Command winget -ErrorAction SilentlyContinue) {\n  Write-Host 'Winget is already installed on your PC.' -ForegroundColor Green\n} else {\n  try {\n    $progressPreference = 'silentlyContinue'\n    Invoke-WebRequest -Uri 'https://aka.ms/getwinget' -OutFile 'winget.msixbundle'\n    Add-AppxPackage 'winget.msixbundle'\n    Remove-Item 'winget.msixbundle' -Force\n    Write-Host 'Winget installed successfully.' -ForegroundColor Green\n  } catch {\n    Write-Host ('Error installing Winget: ' + $_.Exception.Message) -ForegroundColor Red\n  }\n}\nRead-Host 'Press Enter to close'\n",
                    },
                },
                ToolItem {
                    name: "Everything Search",
                    action: Action::Cmd("echo Installing Everything via Chocolatey... && choco upgrade everything -y --force --install-if-not-installed --no-desktop-shortcut && echo. && echo Everything installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "RustDesk",
                    action: Action::Cmd("echo Installing RustDesk via Chocolatey... && choco upgrade rustdesk -y --force --install-if-not-installed --no-desktop-shortcut && echo. && echo RustDesk installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "HiBit Uninstaller",
                    action: Action::Cmd("echo Installing HiBit Uninstaller via Winget... && winget upgrade HiBitSoftware.HiBitUninstaller --silent || winget install HiBitSoftware.HiBitUninstaller --accept-package-agreements --accept-source-agreements --silent && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Superfile",
                    action: Action::Cmd("echo Installing Superfile... && powershell -ExecutionPolicy Bypass -Command \"Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://superfile.dev/install.ps1'))\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Alacritty",
                    action: Action::Cmd("echo Installing Alacritty via Chocolatey... && choco upgrade alacritty -y --force --install-if-not-installed --no-desktop-shortcut && echo. && echo Alacritty installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Windows Terminal",
                    action: Action::Package { choco: "microsoft-windows-terminal", winget: "Microsoft.WindowsTerminal" },
                },
                ToolItem {
                    name: "UniGetUI",
                    action: Action::Package { choco: "unigetui", winget: "Devolutions.UniGetUI" },
                },
                ToolItem {
                    name: "Scrcpy GUI",
                    action: Action::Cmd("echo Installing Scrcpy GUI via Winget... && winget upgrade pizi.scrcpygui --silent || winget install pizi.scrcpygui --accept-package-agreements --accept-source-agreements --silent && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "VC++ Runtimes",
                    action: Action::Cmd("echo Installing all Visual C++ Runtimes via winget... && winget upgrade -e --id abbodi1406.vcredist --silent || winget install -e --id abbodi1406.vcredist --accept-package-agreements --accept-source-agreements --silent && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "DirectX Runtime",
                    action: Action::Cmd("echo Installing DirectX End-User Runtime via winget... && winget upgrade -e --id Microsoft.DirectX --silent || winget install -e --id Microsoft.DirectX --accept-package-agreements --accept-source-agreements --silent && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
            ],
        },
        Category {
            col: 3,
            title: "Productivity Apps",
            items: vec![
                ToolItem {
                    name: "Office 365",
                    action: Action::Cmd("echo Downloading Office 365 Setup... && curl.exe -L --retry 3 --retry-delay 2 -o \"%TEMP%\\OfficeSetup.exe\" \"https://c2rsetup.officeapps.live.com/c2r/download.aspx?ProductreleaseID=O365ProPlusRetail&platform=x64&language=en-us&version=O16GA\" && if exist \"%TEMP%\\OfficeSetup.exe\" (echo Launching Office Installer... && start \"\" \"%TEMP%\\OfficeSetup.exe\") else (echo Download failed.) && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem { name: "Chrome", action: Action::Package { choco: "googlechrome", winget: "Google.Chrome" } },
                ToolItem { name: "Zen Browser", action: Action::Package { choco: "zen-browser", winget: "Zen-Team.Zen-Browser" } },
                ToolItem { name: "OBS Studio", action: Action::Package { choco: "obs-studio", winget: "OBSProject.OBSStudio" } },
                ToolItem { name: "LocalSend", action: Action::Package { choco: "localsend.install", winget: "LocalSend.LocalSend" } },
                ToolItem { name: "Notepad++", action: Action::Package { choco: "notepadplusplus", winget: "Notepad++.Notepad++" } },
                ToolItem { name: "ShareX", action: Action::Package { choco: "sharex", winget: "ShareX.ShareX" } },
                ToolItem { name: "qBittorrent", action: Action::Package { choco: "qbittorrent", winget: "qBittorrent.qBittorrent" } },
            ],
        },
        // Column 4
        Category {
            col: 4,
            title: "Win Tools",
            items: vec![
                ToolItem {
                    name: "TestDisk",
                    action: Action::Cmd("echo Downloading TestDisk... && curl.exe -L --retry 3 --retry-delay 2 -o \"%USERPROFILE%\\Downloads\\testdisk-7.3-WIP.win64.zip\" \"https://www.cgsecurity.org/Download_and_donate.php/testdisk-7.3-WIP.win64.zip\" && echo. && echo Downloaded to Downloads folder. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "FreeRecover",
                    action: Action::Cmd("echo Downloading FreeRecover... && curl.exe -L --retry 3 --retry-delay 2 -o \"%TEMP%\\FreeRecover.exe\" \"https://sourceforge.net/projects/freerecover/files/FreeRecover.exe\" && \"%TEMP%\\FreeRecover.exe\" && pause >nul && exit"),
                },
                ToolItem {
                    name: "Kickass Undelete",
                    action: Action::Cmd("echo Downloading Kickass Undelete... && curl.exe -L --retry 3 --retry-delay 2 -o \"%TEMP%\\KickassUndelete.exe\" \"https://sourceforge.net/projects/kickassundelete/files/Kickass%20Undelete%201.5.5/KickassUndelete_1.5.5.exe/download\" && \"%TEMP%\\KickassUndelete.exe\" && pause >nul && exit"),
                },
                ToolItem { name: "CPU-Z", action: Action::Package { choco: "cpuz", winget: "CPUID.CPU-Z" } },
                ToolItem { name: "HWiNFO", action: Action::Package { choco: "hwinfo", winget: "REALiX.HWiNFO" } },
                ToolItem { name: "GPU-Z", action: Action::Package { choco: "gpu-z", winget: "TechPowerUp.GPU-Z" } },
                ToolItem { name: "CrystalDiskInfo", action: Action::Package { choco: "crystaldiskinfo", winget: "CrystalDewWorld.CrystalDiskInfo" } },
                ToolItem { name: "CrystalDiskMark", action: Action::Package { choco: "crystaldiskmark", winget: "CrystalDewWorld.CrystalDiskMark" } },
                ToolItem {
                    name: "DriverStore Explorer",
                    action: Action::Cmd("echo Checking/Installing DriverStore Explorer via Winget... && winget upgrade lostindark.DriverStoreExplorer --silent || winget install lostindark.DriverStoreExplorer --accept-package-agreements --accept-source-agreements --silent && start /b rapr && pause >nul && exit"),
                },
                ToolItem { name: "Ventoy", action: Action::Package { choco: "ventoy", winget: "Ventoy.Ventoy" } },
                ToolItem { name: "Rufus", action: Action::Package { choco: "rufus", winget: "Rufus.Rufus" } },
                ToolItem { name: "AnyBurn", action: Action::Package { choco: "anyburn", winget: "PowerSoftware.AnyBurn" } },
                ToolItem {
                    name: "Git Cloner",
                    action: Action::Cmd("echo === Git Cloner === && curl -L -o \"%TEMP%\\git_batch_cloner.py\" https://raw.githubusercontent.com/afnan-nex/git-batch-cloner/main/git_batch_cloner.py && python \"%TEMP%\\git_batch_cloner.py\" && pause >nul && exit"),
                },
                ToolItem {
                    name: "Downly",
                    action: Action::Cmd("echo === Downly === && aria2c >nul 2>&1 || choco upgrade aria2 -y --force --install-if-not-installed && curl -L -o Downly.py https://raw.githubusercontent.com/afnan-nex/Downly/main/Downly.py && python -m pip install customtkinter aria2p pillow && python Downly.py && pause >nul && exit"),
                },
                ToolItem {
                    name: "Monkeytype tui",
                    action: Action::Cmd("echo === Monkeytype TUI === && curl -L -o monkeytype_tui.py https://raw.githubusercontent.com/afnan-nex/monkeytype-tui/main/monkeytype_tui.py && python -m pip install --upgrade textual && python monkeytype_tui.py && pause >nul && exit"),
                },
            ],
        },
    ]
}

pub fn dev_categories() -> Vec<Category> {
    vec![
        // Column 0: IDE
        Category {
            col: 0,
            title: "IDE",
            items: vec![
                ToolItem { name: "AntiGravity IDE", action: Action::Package { choco: "antigravity-ide", winget: "Google.Antigravity" } },
                ToolItem { name: "VS Code", action: Action::Package { choco: "vscode", winget: "Microsoft.VisualStudioCode" } },
                ToolItem { name: "Zed Editor", action: Action::Package { choco: "zed-editor", winget: "ZedIndustries.Zed" } },
                ToolItem {
                    name: "Cursor IDE",
                    action: Action::Cmd("echo Installing Cursor IDE via Chocolatey... && choco upgrade cursoride -y --force --install-if-not-installed --no-desktop-shortcut && echo. && echo Cursor IDE installation completed. && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem { name: "Android Studio", action: Action::Package { choco: "androidstudio", winget: "Google.AndroidStudio" } },
            ],
        },
        // Column 1: CLI Agents
        Category {
            col: 1,
            title: "CLI Agents",
            items: vec![
                ToolItem {
                    name: "Agy",
                    action: Action::Cmd("echo Installing Agy... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://antigravity.google/cli/install.ps1 | iex\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Antigravity Manager",
                    action: Action::Cmd("echo Installing Antigravity Manager... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm https://raw.githubusercontent.com/lbjlaq/Antigravity-Manager/main/install.ps1 | iex\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Opencode",
                    action: Action::Cmd("echo Installing Opencode... && npm install -g @opencode/cli --verbose && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Claude Code",
                    action: Action::Cmd("echo Installing Claude Code... && npm install -g @anthropic-ai/claude-code --verbose && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Claude Code Router",
                    action: Action::Cmd("echo Installing Claude Code Router... && npm install -g @musistudio/claude-code-router && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Codebuff",
                    action: Action::Cmd("echo Installing Codebuff... && npm install -g codebuff && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Omniroute",
                    action: Action::Cmd("echo Installing Omniroute... && npm install -g omniroute && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
            ],
        },
        // Column 2: Automation
        Category {
            col: 2,
            title: "Automation",
            items: vec![
                ToolItem {
                    name: "n8n Workflow Automation",
                    action: Action::Cmd("echo Installing n8n Workflow Automation... && npm install -g n8n@latest --verbose && setx NODES_EXCLUDE \"[]\" && setx N8N_UNVERIFIED_PACKAGES_ENABLED \"true\" && setx N8N_RUNNERS_TASK_TIMEOUT \"300\" && setx N8N_COMPRESSION_NODE_MAX_DECOMPRESSED_SIZE_BYTES \"2147483648\" && setx N8N_COMPRESSION_NODE_MAX_ZIP_ENTRIES \"5000\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Google Workspace CLI (GWS)",
                    action: Action::Cmd("echo Installing Google Workspace CLI... && npm install -g @googleworkspace/cli && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "Hermes GUI",
                    action: Action::PowerShellScript {
                        filename: "install_hermes_gui.ps1",
                        script: "Write-Host '=== Installing Hermes Desktop GUI ===' -ForegroundColor Cyan\n[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12\ntry {\n  $api = Invoke-RestMethod 'https://api.github.com/repos/NousResearch/hermes-agent/releases/latest'\n  $asset = $api.assets | Where-Object { $_.name -match '\\.exe$' } | Select-Object -First 1\n  if ($asset) {\n    $tmp = Join-Path $env:TEMP $asset.name\n    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp\n    Start-Process $tmp\n  } else {\n    Start-Process 'https://hermes-agent.nousresearch.com/desktop'\n  }\n} catch {\n  Start-Process 'https://hermes-agent.nousresearch.com/desktop'\n}\nRead-Host 'Press Enter to close'\n",
                    },
                },
                ToolItem {
                    name: "Hermes CLI",
                    action: Action::Cmd("echo Installing Hermes CLI... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"irm 'https://raw.githubusercontent.com/NousResearch/hermes-agent/main/scripts/install.ps1' | iex\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
                ToolItem {
                    name: "OpenClaw",
                    action: Action::Cmd("echo Installing OpenClaw... && npm install -g openclaw@latest --allow-scripts=openclaw || powershell -NoProfile -ExecutionPolicy Bypass -Command \"iwr -useb 'https://openclaw.ai/install.ps1' | iex\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
                },
            ],
        },
        // Column 3: Languages
        Category {
            col: 3,
            title: "Languages",
            items: vec![
                ToolItem { name: "MinGW (C/C++)", action: Action::Package { choco: "mingw", winget: "MSYS2.MSYS2" } },
                ToolItem { name: "Rust", action: Action::Package { choco: "rustup.install", winget: "Rustlang.Rustup" } },
                ToolItem { name: "Java", action: Action::Package { choco: "openjdk", winget: "EclipseAdoptium.Temurin.21.JDK" } },
                ToolItem { name: "Eclipse Temurin JDK (Hotspot)", action: Action::Package { choco: "temurin21", winget: "EclipseAdoptium.Temurin.21.JDK" } },
            ],
        },
        // Column 4: TUI & Other Dev
        Category {
            col: 4,
            title: "TUI",
            items: vec![
                ToolItem { name: "gh cli", action: Action::Package { choco: "gh", winget: "GitHub.cli" } },
                ToolItem { name: "lazy git", action: Action::Package { choco: "lazygit", winget: "JesseDuffield.lazygit" } },
                ToolItem { name: "lazy docker", action: Action::Package { choco: "lazydocker", winget: "JesseDuffield.Lazydocker" } },
            ],
        },
        Category {
            col: 4,
            title: "Other Dev",
            items: vec![
                ToolItem { name: "Flutter", action: Action::Package { choco: "flutter", winget: "Flutter.Flutter" } },
                ToolItem { name: "Android SDK Binary", action: Action::Package { choco: "android-sdk", winget: "Google.AndroidStudio" } },
                ToolItem { name: "Android NDK", action: Action::Package { choco: "android-ndk", winget: "Google.AndroidStudio" } },
            ],
        },
    ]
}

pub fn tweak_items() -> Vec<TweakItem> {
    vec![
        TweakItem {
            name: "Context Menu Style",
            category: "System Tweaks",
            description: "Run: Modern Windows 11 context menu  |  Revert: Classic Windows 10 context menu",
            on: Action::PowerShellScript {
                filename: "set_win11_context_menu.ps1",
                script: "Write-Host 'Restoring default Windows 11 context menu...' -ForegroundColor Cyan\nreg delete 'HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}' /f 2>$null\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "set_win10_context_menu.ps1",
                script: "Write-Host 'Enabling classic Windows 10 context menu...' -ForegroundColor Cyan\n$k = 'HKCU:\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32'\nif (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }\nSet-ItemProperty -Path $k -Name '(Default)' -Value '' -Force | Out-Null\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Ultimate Performance",
            category: "System Tweaks",
            description: "Run: Unlock & activate Ultimate Performance power plan  |  Revert: Restore Balanced plan",
            on: Action::PowerShellScript {
                filename: "set_ultimate_perf.ps1",
                script: "Write-Host 'Activating Ultimate Performance Power Plan...' -ForegroundColor Cyan\n$out = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 2>&1\n$m = ($out | Select-String -Pattern '([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})')\nif ($m) { powercfg -setactive $m.Matches[0].Value } else { powercfg -setactive e9a42b02-d5df-448d-aa00-03f14749eb61 }\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "reset_ultimate_perf.ps1",
                script: "Write-Host 'Restoring Balanced Power Plan...' -ForegroundColor Cyan\npowercfg -setactive 381b4222-f694-41f0-9685-ff5bb260df2e\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Show Ext & Hidden Files",
            category: "System Tweaks",
            description: "Run: Show known file extensions and hidden files in Explorer  |  Revert: Restore defaults",
            on: Action::PowerShellScript {
                filename: "set_show_ext.ps1",
                script: "$k='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced'\nSet-ItemProperty -Path $k -Name HideFileExt -Value 0 -Force\nSet-ItemProperty -Path $k -Name Hidden -Value 1 -Force\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "reset_show_ext.ps1",
                script: "$k='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced'\nSet-ItemProperty -Path $k -Name HideFileExt -Value 1 -Force\nSet-ItemProperty -Path $k -Name Hidden -Value 2 -Force\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Done!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Enable Long Paths",
            category: "System Tweaks",
            description: "Run: Remove Windows 260-character MAX_PATH file path limit  |  Revert: Restore default 260-char limit",
            on: Action::PowerShellScript {
                filename: "enable_long_paths.ps1",
                script: "$k='HKLM:\\SYSTEM\\CurrentControlSet\\Control\\FileSystem'\nSet-ItemProperty -Path $k -Name LongPathsEnabled -Value 1 -Type DWord -Force\n$p='HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\System'\nif (-not (Test-Path $p)) { New-Item -Path $p -Force | Out-Null }\nSet-ItemProperty -Path $p -Name EnableLongPaths -Value 1 -Type DWord -Force\nWrite-Host 'Win32 Long Paths enabled!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "disable_long_paths.ps1",
                script: "Set-ItemProperty -Path 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\FileSystem' -Name LongPathsEnabled -Value 0 -Type DWord -Force\nRemove-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\System' -Name EnableLongPaths -ErrorAction SilentlyContinue\nWrite-Host 'Default MAX_PATH restored.' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Disable Start Bing Search",
            category: "System Tweaks",
            description: "Run: Disable Bing/web search in Windows Start Menu  |  Revert: Enable Bing search",
            on: Action::PowerShellScript {
                filename: "disable_bing_search.ps1",
                script: "$k='HKCU:\\Software\\Policies\\Microsoft\\Windows\\Explorer'\nif (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }\nSet-ItemProperty -Path $k -Name DisableSearchBoxSuggestions -Value 1 -Type DWord -Force\n$s='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Search'\nif (-not (Test-Path $s)) { New-Item -Path $s -Force | Out-Null }\nSet-ItemProperty -Path $s -Name BingSearchEnabled -Value 0 -Type DWord -Force\nSet-ItemProperty -Path $s -Name CortanaConsent -Value 0 -Type DWord -Force\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Bing search disabled!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "enable_bing_search.ps1",
                script: "Remove-ItemProperty -Path 'HKCU:\\Software\\Policies\\Microsoft\\Windows\\Explorer' -Name DisableSearchBoxSuggestions -ErrorAction SilentlyContinue\nRemove-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Search' -Name BingSearchEnabled -ErrorAction SilentlyContinue\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Bing search restored.' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Instant Menu Delay",
            category: "System Tweaks",
            description: "Run: Remove right-click & flyout menu delay (0ms)  |  Revert: Restore Windows default (400ms)",
            on: Action::PowerShellScript {
                filename: "set_menu_delay.ps1",
                script: "Set-ItemProperty -Path 'HKCU:\\Control Panel\\Desktop' -Name MenuShowDelay -Value '0' -Type String -Force\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Menu delay set to 0ms!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "reset_menu_delay.ps1",
                script: "Set-ItemProperty -Path 'HKCU:\\Control Panel\\Desktop' -Name MenuShowDelay -Value '400' -Type String -Force\nStop-Process -Name explorer -Force -ErrorAction SilentlyContinue\nStart-Process explorer.exe\nWrite-Host 'Menu delay restored to 400ms.' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Hover Window (X-Mouse)",
            category: "System Tweaks",
            description: "Run: Focus window on hover (100ms delay)  |  Revert: Restore default click-to-activate",
            on: Action::Ps1Function("Enable-HoverWindowActivation"),
            off: Some(Action::Ps1Function("Disable-HoverWindowActivation")),
        },
        TweakItem {
            name: "ShareX OCR Workflows",
            category: "System Tweaks",
            description: "Run: Install ShareX, set PrtScr (Copy+Save) & Alt+PrtScr (Silent OCR)  |  Revert: Restore backups",
            on: Action::Ps1Function("Enable-ShareXOCRWorkflow"),
            off: Some(Action::Ps1Function("Disable-ShareXOCRWorkflow")),
        },
        TweakItem {
            name: "ShareX Disable Sounds",
            category: "System Tweaks",
            description: "Run: Turn off ShareX capture/completion sounds  |  Revert: Restore previous sound settings",
            on: Action::Ps1Function("Disable-ShareXSounds"),
            off: Some(Action::Ps1Function("Enable-ShareXSounds")),
        },
        TweakItem {
            name: "Touchpad Gestures",
            category: "System Tweaks",
            description: "Run: 3F tap=Copy, 4F tap=Paste, 3F hold=Select All, swipe=Max/Min/Switch  |  Revert: Defaults",
            on: Action::Ps1Function("Enable-TouchpadGestures"),
            off: Some(Action::Ps1Function("Disable-TouchpadGestures")),
        },
        TweakItem {
            name: "Fix Taskbar Drag & Drop",
            category: "System Tweaks",
            description: "Run: Set EnableLUA=1 & FilterAdministratorToken=1 (reboot required)  |  Revert: Restore backup",
            on: Action::Ps1Function("Enable-TaskbarDragDrop"),
            off: Some(Action::Ps1Function("Disable-TaskbarDragDrop")),
        },
        TweakItem {
            name: "Turn Off System Sounds",
            category: "System Tweaks",
            description: "Run: Switch Windows sound scheme to No Sounds (silence system alerts)  |  Revert: Restore Windows Default sounds",
            on: Action::PowerShellScript {
                filename: "disable_system_sounds.ps1",
                script: "Write-Host 'Turning off Windows system sounds...' -ForegroundColor Cyan\n$s = 'HKCU:\\AppEvents\\Schemes'\nSet-ItemProperty -Path $s -Name '(Default)' -Value '.None' -Force\nGet-ChildItem 'HKCU:\\AppEvents\\Schemes\\Apps' -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -eq '.Current' } | ForEach-Object { Set-ItemProperty -Path $_.PSPath -Name '(Default)' -Value '' -ErrorAction SilentlyContinue }\nWrite-Host 'System sounds turned off (No Sounds scheme applied)!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "enable_system_sounds.ps1",
                script: "Write-Host 'Restoring Windows Default system sounds...' -ForegroundColor Cyan\n$s = 'HKCU:\\AppEvents\\Schemes'\nSet-ItemProperty -Path $s -Name '(Default)' -Value '.Default' -Force\nGet-ChildItem 'HKCU:\\AppEvents\\Schemes\\Apps' -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -eq '.Current' } | ForEach-Object {\n  $parent = Split-Path $_.PSPath -Parent\n  $defPath = Join-Path $parent '.Default'\n  if (Test-Path $defPath) {\n    $val = (Get-ItemProperty -Path $defPath -Name '(Default)' -ErrorAction SilentlyContinue).'(Default)'\n    if ($null -ne $val) { Set-ItemProperty -Path $_.PSPath -Name '(Default)' -Value $val -ErrorAction SilentlyContinue }\n  }\n}\nWrite-Host 'Windows Default system sounds restored!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Dark / Light Theme",
            category: "System Tweaks",
            description: "Run: Apply Windows Dark Theme  |  Revert: Apply Windows Light Theme",
            on: Action::PowerShellScript {
                filename: "set_dark_theme.ps1",
                script: "$k='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize'\nif (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }\nSet-ItemProperty -Path $k -Name AppsUseLightTheme -Value 0 -Type DWord -Force\nSet-ItemProperty -Path $k -Name SystemUsesLightTheme -Value 0 -Type DWord -Force\nWrite-Host 'Dark Mode applied!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "set_light_theme.ps1",
                script: "$k='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize'\nif (-not (Test-Path $k)) { New-Item -Path $k -Force | Out-Null }\nSet-ItemProperty -Path $k -Name AppsUseLightTheme -Value 1 -Type DWord -Force\nSet-ItemProperty -Path $k -Name SystemUsesLightTheme -Value 1 -Type DWord -Force\nWrite-Host 'Light Mode applied!' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "God Mode Folder",
            category: "System Tweaks",
            description: "Run: Create GodMode master control folder on Desktop  |  Revert: Remove GodMode folder",
            on: Action::GodModeCreate,
            off: Some(Action::GodModeRemove),
        },
        TweakItem {
            name: "CMD Color 0a",
            category: "System Tweaks",
            description: "Run: Set Command Prompt color scheme to Matrix green (0a)  |  Revert: Reset default color",
            on: Action::PowerShellScript {
                filename: "set_cmd0a.ps1",
                script: "Invoke-WebRequest -Uri 'https://raw.githubusercontent.com/afnan-nex/my-fav-scripts/main/cmd-clr-to-0a.cmd' -OutFile 'cmd-clr-to-0a.cmd'\nStart-Process 'cmd-clr-to-0a.cmd' -WindowStyle Minimized\nRead-Host 'Press Enter to close'\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "reset_cmd0a.ps1",
                script: "Remove-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Command Processor' -Name 'AutoRun' -ErrorAction SilentlyContinue\nWrite-Host 'CMD color reset to default.' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        TweakItem {
            name: "Cursor / Elegant Theme",
            category: "System Tweaks",
            description: "Run: Download and apply custom Elegant cursor scheme  |  Revert: Restore default cursor",
            on: Action::BatchScript {
                filename: "install_cursor.bat",
                script: "@echo off\r\ncd /d \"%TEMP%\"\r\nif exist Elegant rd /s /q Elegant\r\ncurl -L -o Elegant.zip https://github.com/afnan-nex/Elegant/archive/refs/heads/main.zip\r\ntar -xf Elegant.zip\r\ndel Elegant.zip\r\nrename Elegant-main Elegant\r\ncd /d Elegant\r\ncall apply_cursors.cmd\r\npause\r\n",
            },
            off: Some(Action::PowerShellScript {
                filename: "reset_cursor.ps1",
                script: "Set-ItemProperty -Path 'HKCU:\\Control Panel\\Cursors' -Name '(Default)' -Value 'Windows Default' -ErrorAction SilentlyContinue\nSet-ItemProperty -Path 'HKCU:\\Control Panel\\Cursors' -Name 'Scheme Source' -Value 0 -ErrorAction SilentlyContinue\nrundll32.exe user32.dll,UpdatePerUserSystemParameters\nWrite-Host 'Default cursor restored.' -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            }),
        },
        // Maintenance
        TweakItem {
            name: "Clean Temp & Cache",
            category: "Maintenance",
            description: "Run: Clean temporary files, Windows cache, and prefetch junk",
            on: Action::PowerShellScript {
                filename: "clear_temp_junk.ps1",
                script: "$paths = @($env:TEMP, \"$env:SystemRoot\\Temp\", \"$env:SystemRoot\\Prefetch\")\n$c = 0\nforeach ($p in $paths) { if (Test-Path $p) { Get-ChildItem -Path $p -Recurse -Force -ErrorAction SilentlyContinue | ForEach-Object { try { Remove-Item $_.FullName -Recurse -Force -ErrorAction SilentlyContinue; $c++ } catch {} } } }\nWrite-Host \"Cleanup completed ($c items processed).\" -ForegroundColor Green\nRead-Host 'Press Enter to close'\n",
            },
            off: None,
        },
        TweakItem {
            name: "Flush DNS Cache",
            category: "Maintenance",
            description: "Run: Flush and reset Windows DNS resolver cache (ipconfig /flushdns)",
            on: Action::Cmd("ipconfig /flushdns && echo. && echo Press any key to exit . . . && pause >nul && exit"),
            off: None,
        },
        TweakItem {
            name: "Restart Explorer",
            category: "Maintenance",
            description: "Run: Restart Windows Explorer (explorer.exe) to refresh taskbar, shell, and touchpad settings",
            on: Action::Cmd("taskkill /f /im explorer.exe && start explorer.exe"),
            off: None,
        },
        // PowerShell Tweaks
        TweakItem {
            name: "See Execution Policy",
            category: "PowerShell Tweaks",
            description: "Inspect current PowerShell execution policy across all scopes",
            on: Action::Cmd("echo Current Execution Policy: && powershell -NoProfile -ExecutionPolicy Bypass -Command \"Get-ExecutionPolicy -List\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
            off: None,
        },
        TweakItem {
            name: "Unrestrict Policy",
            category: "PowerShell Tweaks",
            description: "Run: Set PowerShell policy to Unrestricted  |  Revert: Set policy to Restricted",
            on: Action::Cmd("echo Setting PowerShell Execution Policy to Unrestricted... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"Set-ExecutionPolicy Unrestricted -Force -Scope CurrentUser; Set-ExecutionPolicy Unrestricted -Force -Scope LocalMachine; Write-Host 'Policy updated.'\" && echo. && echo Press any key to exit . . . && pause >nul && exit"),
            off: Some(Action::Cmd("echo Setting PowerShell Execution Policy to Restricted... && powershell -NoProfile -ExecutionPolicy Bypass -Command \"Set-ExecutionPolicy Restricted -Force -Scope CurrentUser; Set-ExecutionPolicy Restricted -Force -Scope LocalMachine; Write-Host 'Policy set to Restricted.'\" && echo. && echo Press any key to exit . . . && pause >nul && exit")),
        },
    ]
}

pub fn settings_items() -> Vec<SettingItem> {
    vec![
        SettingItem { name: "Sync Time (Auto Fix)", action: Action::Ps1Function("Sync-SystemTime") },
        SettingItem { name: "Date & Time Settings", action: Action::OpenShell("timedate.cpl", "") },
        SettingItem { name: "Environment Variables", action: Action::OpenShell("rundll32.exe", "sysdm.cpl,EditEnvironmentVariables") },
        SettingItem { name: "Network Connections", action: Action::OpenShell("ncpa.cpl", "") },
        SettingItem { name: "Sound Control Panel", action: Action::OpenShell("mmsys.cpl", "") },
        SettingItem { name: "Windows Services", action: Action::OpenShell("services.msc", "") },
        SettingItem { name: "Installed Programs", action: Action::OpenShell("appwiz.cpl", "") },
        SettingItem { name: "Windows Security", action: Action::OpenUrl("windowsdefender:") },
        SettingItem { name: "Classic Control Panel", action: Action::OpenShell("control.exe", "") },
        SettingItem { name: "Devices and Printers", action: Action::OpenShell("explorer.exe", "shell:::{A8A91A66-3A7D-4424-8D24-04E180695C7A}") },
        SettingItem { name: "Mouse Properties", action: Action::OpenShell("main.cpl", "") },
        SettingItem { name: "Task Manager", action: Action::OpenShell("taskmgr.exe", "") },
        SettingItem { name: "Device Manager", action: Action::OpenShell("devmgmt.msc", "") },
        SettingItem { name: "Disk Management", action: Action::OpenShell("diskmgmt.msc", "") },
        SettingItem { name: "System Properties", action: Action::OpenShell("sysdm.cpl", "") },
        SettingItem { name: "System Config (MSConfig)", action: Action::OpenShell("msconfig.exe", "") },
        SettingItem { name: "Power Options", action: Action::OpenShell("powercfg.cpl", "") },
    ]
}
