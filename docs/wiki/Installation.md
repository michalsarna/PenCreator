🌐 **English** · [Polski](Instalacja) · [简体中文](Installation-ZH) · [한국어](Installation-KO)

# Installation

Every release on the [Releases page](https://github.com/michalsarna/PenCreator/releases) holds ready-made packages and archives for each system, plus `SHA256SUMS.txt` to verify the downloads (`sha256sum -c SHA256SUMS.txt`). Releases are immutable: once published, their files cannot be changed.

| System | Installer / package | Archive |
|---|---|---|
| Windows 10/11 (64-bit) | `pencreator-vX.Y.Z-windows-x86_64-setup.exe` | `pencreator-vX.Y.Z-windows-x86_64.zip` |
| macOS, Apple silicon (M1 and later) | `pencreator-vX.Y.Z-macos-arm64.dmg` | – |
| macOS, Intel | `pencreator-vX.Y.Z-macos-x86_64.dmg` | – |
| Debian / Ubuntu and derivatives, x86_64 | `pencreator-vX.Y.Z-linux-amd64.deb` | `pencreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Debian / Ubuntu and derivatives, ARM64 | `pencreator-vX.Y.Z-linux-arm64.deb` | `pencreator-vX.Y.Z-linux-arm64.tar.gz` |
| Fedora, openSUSE, x86_64 | `pencreator-vX.Y.Z-linux-x86_64.rpm` | `pencreator-vX.Y.Z-linux-x86_64.tar.gz` |
| Fedora, openSUSE, ARM64 | `pencreator-vX.Y.Z-linux-aarch64.rpm` | `pencreator-vX.Y.Z-linux-arm64.tar.gz` |
| Other Linux | – | the `.tar.gz` above |
| FreeBSD, x86_64 | – | `pencreator-vX.Y.Z-freebsd-x86_64.tar.gz` |

## Package managers

The release is also available through package managers, which install the newest version and update it:

| System | Command |
|---|---|
| macOS (Homebrew) | `brew install --cask michalsarna/tap/pencreator` (later `brew upgrade`) |
| Windows (Scoop) | `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`, then `scoop install pencreator` (later `scoop update pencreator`) |
| Windows (winget) | `winget install MichalSarna.PenCreator` once Microsoft has accepted the package into its catalogue (submitted, waiting for review) |

The Homebrew cask and the Scoop manifest follow every release by themselves. The macOS app is not notarized, so the first time see the note in the *macOS* section below. An Arch Linux (AUR) package is prepared but not published yet.

## Windows
Run the `-setup.exe` installer (Start-menu entry and an uninstaller in *Settings → Apps*) or unpack the `.zip` anywhere and start `pencreator.exe`. The installer is not code-signed, so Windows SmartScreen may warn: *More info → Run anyway*.

**No OpenGL 2 on the computer** (a virtual machine, a remote desktop, only the basic display driver): the window is drawn with DirectX 12, which comes with Windows; there is nothing to set. When neither works the program says so in a message; a newer driver of the graphics card usually helps. If the window opens but is drawn wrong, set `CREATOR_WINDOW=directx` in the environment to use DirectX 12 from the start.

## macOS
Open the `.dmg` for your Mac (*Apple menu → About This Mac* tells you whether it is Apple silicon or Intel) and drag *PenCreator* to *Applications*. The app is only ad-hoc signed, not notarized: the first time use **right-click → Open → Open**. If macOS says the app is "damaged", remove the quarantine flag once:

```sh
xattr -dr com.apple.quarantine /Applications/PenCreator.app
```

## Linux
Install the `.deb` (`sudo apt install ./pencreator-vX.Y.Z-linux-amd64.deb`), on Fedora or openSUSE the `.rpm` (`sudo dnf install ./pencreator-vX.Y.Z-linux-x86_64.rpm`, openSUSE: `sudo zypper install ./...`; it needs a recent glibc, so not RHEL / Alma / Rocky 9), or unpack the `.tar.gz` and run `pencreator`. The program needs the usual X11 / Wayland and OpenGL libraries (`libxkbcommon-x11-0`, `libgl1`); the `.deb` and the `.rpm` list them.

## Project files (.cre)

The installed program opens project files (`.cre`) with a double click. All the programs (LightCreator, MillCreator, PenCreator, BaseCreator) share the type of file, and the one installed or updated last has it: on Windows the installer gives it to its program (uninstalling leaves the files with another program that has them); on macOS and Linux the program takes them the first time a new version starts. A choice made in the system (*Open with → Always*) stays first.

A project created in another of the programs opens after a window: **Open in …** when that program is installed, **Download …** (its part of the page of the programs) when it is not, **Open here** or **Cancel**. **Don't show again** switches the window off; **Settings → Program options → Projects of other programs** switches it on again. The buttons stand side by side: **Open here** (green), **Open in …** or **Download …** (blue) and **Cancel** (orange). A project created in BaseCreator opens without the window.

## FreeBSD
Unpack `pencreator-vX.Y.Z-freebsd-x86_64.tar.gz` and run `pencreator`. It needs a few packages and an X11 or Wayland desktop (as root):

```sh
pkg install libudev-devd libxkbcommon mesa-libs ffmpeg
```

`ffmpeg` is for network (IP) cameras; USB cameras do not work on FreeBSD yet (the camera says so). The plotter on USB is `/dev/cuaU0`: add yourself to the group `dialer` (`pw groupmod dialer -m $USER`, then log in again). Built and its tests run on FreeBSD 15.0 (x86_64 only); not yet tried on a FreeBSD desktop. To build it from source there: `pkg install rust pkgconf libudev-devd evdev-proto` first.

## From source
```sh
git clone https://github.com/michalsarna/PenCreator
cd PenCreator
cargo run --release -p pencreator
```
Add `--features camera` for cameras of the computer. baseCreator is fetched by Cargo from its tag.
