# POSTAL 2 for iOS

The iOS target is an Xcode app that links the Rust host as a static library. It uses winit's UIKit
event loop, Bevy rendering, the existing game runtime, and the on-screen touch controls. The app
does not contain POSTAL 2 data; you must provide your own game installation.

## Build

### Signed iPhone/iPad build without local Xcode

The repository's **Actions → ios → Run workflow** can build an Ad Hoc IPA on GitHub's macOS
runner. Dispatch it from the repository's default branch. Before running it, add these Actions
repository secrets:

- `IOS_CERTIFICATE_P12_BASE64`: base64-encoded Apple Distribution `.p12` certificate.
- `IOS_CERTIFICATE_PASSWORD`: password used when exporting the `.p12`.
- `IOS_PROVISIONING_PROFILE_BASE64`: base64-encoded Ad Hoc provisioning profile for
  `com.postal2.app.ios` that includes your iPhone/iPad UDID.
- `IOS_TEAM_ID`: your Apple Developer Team ID.

The workflow verifies the profile's Team ID, bundle ID, and Ad Hoc signing mode, then uploads
`Postal2-iOS-AdHoc` as a short-lived workflow artifact. Download the IPA from the completed run and
install it using Apple Configurator or an iOS device-management/install service. The included
profile only permits installation on devices registered in that profile.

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
