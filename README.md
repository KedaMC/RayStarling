> **Repository note:** This branch is also used for Horizon mod API development. It is a modding-focused fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon), not the official Horizon repository. Its work includes native hooks, the Host API, handles, Parts, attachments, mod loading and WebAssembly mods. The API is evolving; see [modding issue #771](https://github.com/arismoko/horizon/issues/771), the [project board](https://github.com/users/arismoko/projects/1) and the documentation in docs/modding/. Report mod API and mod-loading issues in this fork; unrelated game issues belong upstream. The fork's launcher and Nightly builds are available from its [releases](https://github.com/arismoko/horizon/releases). For a daily change summary, see the [generated changelog](https://github.com/arismoko/horizon/blob/changelog/CHANGELOG.md).

---

<p align="center">
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="https://github.com/ludovic111/horizon"><img src="https://img.shields.io/badge/fork%20of-Horizon-F0795A" alt="Fork of Horizon"></a>
  <img src="https://img.shields.io/badge/platform-Android-2A2470" alt="Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B2F7E" alt="MIT license"></a>
  <a href="https://discord.gg/7xcp8Y5nkv"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p align="center">
  <a href="#download"><b>Download</b></a> ·
  <a href="#features"><b>Features</b></a> ·
  <a href="#android-status"><b>Android status</b></a> ·
  <a href="#mods"><b>Mods</b></a> ·
  <a href="#build-from-source"><b>Build from source</b></a> ·
  <a href="https://github.com/ludovic111/horizon"><b>Horizon</b></a>
</p>

# Starling

**Starling is a lightweight, native Android port of Minecraft: Java Edition 26.3**, based on [Horizon](https://github.com/ludovic111/horizon), a Rust implementation of the Java game. It uses Java Edition worlds, gameplay rules and terrain generation without requiring a Java runtime during gameplay.

Starling is free, open source and unofficial. It is not approved by or affiliated with Mojang or Microsoft. The app does not include Minecraft code, assets or game data. You must provide your own legally obtained copy of Minecraft: Java Edition.

## Download

Get the latest **[Starling release](https://github.com/starling-client/starling/releases/latest)** or browse [all releases](https://github.com/starling-client/starling/releases). Existing users can update from inside the app. Preview APKs are built by [GitHub Actions](https://github.com/starling-client/starling/actions/workflows/android.yml).

**Requirements:** Android 8 or newer, a compatible graphics driver and approximately 2 GB of free storage. Install the APK matching your device architecture. On first launch, Starling can download and prepare the required game files directly on the phone. Sign in with a Microsoft account that owns Minecraft: Java Edition to access online servers; offline play is also available.

For help, announcements and bug reports, join the [Starling Discord](https://discord.gg/7xcp8Y5nkv).

## Features

- **Java Edition gameplay:** singleplayer, vanilla world generation, mobs, villagers, raids, redstone, commands, HUD and recipe book. Worlds use the vanilla save format, with upgrades handled like Java Edition.
- **Touch controls:** configurable on-screen controls, movement stick or D-pad, tap and crosshair interaction modes, keyboard support, gyroscope aiming and optional haptic feedback.
- **Customizable interface:** move, resize, recolor and adjust the visibility of controls. Bedrock-style inventory and control layouts are available.
- **Accounts and skins:** Microsoft, Ely.by and offline profiles; custom player names and classic or slim skins.
- **Servers:** offline-mode servers and proxy networks, server resource packs, chat features, dialogs, custom armor, models and interactive furniture. Movement modes can be selected per server.
- **Resource and data packs:** load resource packs and supported data-pack features.
- **Shaders:** compatible Iris and OptiFine shader packs, including Complementary, MakeUp, BSL, Photon and Bliss. Starling also includes **Starling Visuals**, a shader pack designed for mobile devices.
- **Mods:** native Horizon mods (.hnmod) and content mods (.hmod). Native mod compilation is currently available on ARM64.
- **Phone-friendly tools:** device-specific graphics settings, FPS and memory statistics, diagnostics and a shared Starling folder for worlds, packs, mods and screenshots.

See the [Android controls guide](docs/android-controls.md), [account guide](docs/android-accounts.md), [diagnostics guide](docs/android-diagnostics.md) and [roadmap](roadmap/starling.md) for more information.

## Android status

The Android port supports singleplayer, touch controls, accounts, resource packs, servers, gamepads and APK updates. Shader compatibility, performance tuning and mod support are still being improved. Progress and planned work are tracked in the [roadmap](roadmap/starling.md).

Release builds are available for ARM64, ARMv7, x86 and x86_64. Device compatibility and architecture limitations are described in [Android architectures](docs/android-armv7.md).

## Mods

Open a supported mod file with Starling, or place it in the app's storage and manage it from **Options > Mods**.

- **Native mods (.hnmod):** compile from the app. This currently requires ARM64 and an internet connection. Native mods run as part of the game, so use only mods you trust. See the [native mods guide](docs/native-mods.md).
- **Content mods (.hmod):** data-only mods that do not need compilation. See the [mods guide](docs/mods.md).

## Build from source

The Android build requires Rust 1.90+, the Android SDK and NDK, cargo-ndk, JDK 25 and Python 3.10+.

```sh
git clone -b starling https://github.com/starling-client/starling.git
cd starling
python packaging/android/build_apk.py
```

The APK does not include Minecraft files. Starling prepares them on the phone from your own game copy. Developers can also prepare resources on a computer using Horizon's preparation tools and their own Minecraft: Java Edition 26.3 installation. See the build scripts and project documentation for the complete setup.

## License

The project's original work is licensed under [MIT](LICENSE); dependencies retain their respective licenses. Minecraft code and assets belong to Mojang and Microsoft and are governed by the [Minecraft EULA](https://www.minecraft.net/en-us/eula). Prepared game resources must not be committed or redistributed.

See [third-party notices](THIRD_PARTY_NOTICES.md) for dependency credits and licenses.

## Credits

Starling is developed by [JuanLuci](https://github.com/JuanLuci). It is based on [Horizon](https://github.com/ludovic111/horizon), created by [Ludovic Marie](https://github.com/ludovic111).
