# POSTAL 2 for iOS

The iOS target is an Xcode app that links the Rust host as a static library. It uses winit's UIKit
event loop, Bevy rendering, the existing game runtime, and the on-screen touch controls. The app
does not contain POSTAL 2 data; you must provide your own game installation.

## Build

### SideStore build without local Xcode

The repository's **Actions → ios → Run workflow** builds an unsigned iPhone/iPad IPA on GitHub's
macOS runner. Dispatch it from the repository's default branch, then download the
`Postal2-iOS-Unsigned` artifact from the completed run and import the IPA into SideStore. No Apple
signing secrets or Ad Hoc profile are needed in GitHub; SideStore signs the app for your device.

The unsigned IPA is only a build artifact; it must be signed by SideStore before iOS will install
it. SideStore's signing/refresh limits still apply.

### Build locally

On macOS with Xcode and the Rust stable toolchain installed:

1. Open `ios/Postal2.xcodeproj`.
2. Select a connected iPhone/iPad or an iOS Simulator destination.
3. Build and run the `Postal2` scheme. The Xcode build phase builds `p2ios` for the selected Apple
   target and links `libpostal2_ios.a`.

The app is configured for iOS 14 or newer and landscape orientation. Rust currently builds only
the 64-bit iPhone/iPad target and the arm64 simulator target.

## Add your game files

POSTAL 2 data is not redistributed. Copy your own installed game folder into the app's Documents
folder using the Files app or Finder file sharing:

1. Open **Files → On My iPhone/iPad → POSTAL 2** (or use Finder's Files section for the connected
   device).
2. Copy the game folder there, named `POSTAL2`, so it contains `System/` and `Maps/`.
3. Relaunch the app.

Alternatively, place a text file named `game_root.txt` directly in the app's Documents folder with
the full path to the copied game folder on its only line.

The touch overlay is enabled on iOS. Its default layout is used initially; an optional
`touch_layout.txt` in Documents customizes and persists the layout using the existing text format.
Buttons are labeled on iOS, so no additional bundled image assets are needed.
