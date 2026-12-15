<h1 align="center">Otoy Octanerender Enterprise - GPU Rendering Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Otoy Octanerender Enterprise - GPU rendering, network render nodes, DCC integration, OctaneRender</i></p>

<p align="center"><img src="./assets/cover.png" alt="Otoy Octanerender Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://net-core-dark.github.io/otoy-octanerender-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added support for OptiX 8 denoisers in the OctaneRender settings panel, selectable per render target.
* Fixed a crash in the node manager when a network render node reconnected mid-frame during a long animation batch.
* Improved multi-GPU load balancing in the Render Queue so that heterogeneous GPU pairs finish frames within 4 percent of each other.
* Removed the legacy c4dOctane .c4d export path; use the .orbx package format for all Cinema 4D handoffs.
* Updated the bundled CUDA runtime to 12.8 and raised the minimum NVIDIA driver branch to 560.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | OptiX 8 denoisers, node reconnect fix, CUDA 12.8 |
| 2026.1 | 2025-11-04 | ORBX package handoff, render queue statistics panel, spare node failover |
| 2025.4 | 2025-07-22 | Vectron memory reduction, hair material update, Cinema 4D 2025.2 support |
| 2025.3 | 2025-04-08 | Network node compression, AO preset rework, out-of-core textures |
| 2025.2 | 2025-01-15 | AOV output fixes, batch render resume, license seat reporting |

## Core features

* Path-traced and direct lighting render kernels with per-target sample budgets.
* Network rendering across Windows render nodes managed from the Node Manager.
* Live Viewer link into Cinema 4D, Blender, Maya, 3ds Max, and Houdini plugins.
* ORBX and ABC scene interchange with packed textures and camera data.
* AOV, cryptomatte, and light ID passes exported alongside beauty frames.
* Out-of-core geometry and texture streaming for scenes that exceed VRAM.
* Render Queue with checkpointed resume and batch scripting hooks.
* Floating license seat allocation across a studio subnet.

## Migration from previous versions

Octanerender Enterprise 2026.2 reads scene files and ORBX packages saved by the 2025.x line without conversion. The .c4d export path that shipped in 2025.x is gone, and any plugin script calling the old export command will fail at the first handoff; switch those calls to the ORBX writer. Custom denoiser presets stored under the user profile are not carried forward, and node port settings now live in the Node Manager profile rather than in the machine-wide attributes file.

Upgrade by exporting your node list from the Node Manager to a backup file, then installing 2026.2 over the existing installation. On first launch, open Settings and choose Import Legacy Configuration to pull forward GPU device flags, render target templates, and the floating license server address. Point the Node Manager at the exported node list and restart the render daemon on each node.

## FAQ

### Does Octanerender Enterprise still support Kepler and Maxwell GPUs?

No. The CUDA 12.8 runtime in 2026.2 drops Kepler and Maxwell, so cards from those generations are not enumerated in the device list. Turing and newer are required.

### Can I mix GPU generations inside one network render job?

Yes, provided every node runs the same Octanerender Enterprise build. Per-node sample budgets and tile sizes are detected automatically, and the Node Manager flags mismatched builds before a job starts.

### Where did the old .c4d export option go?

It was removed in 2026.2. Use File, Export, ORBX Package instead, which packs geometry, materials, and cameras into one file that any node or DCC plugin can open.
​
### How are render node licenses counted now?

Seats are allocated by the floating license server and reported per machine in the Node Manager. Disconnected nodes release their seat after the keepalive timeout, which defaults to ten minutes.

## Notes

OctaneRender and Otoy are trademarks of Otoy, Inc. Windows is a trademark of Microsoft Corporation. Cinema 4D, Maya, 3ds Max, Blender, and Houdini are trademarks of their respective owners. Build numbers and release dates listed here describe the Windows Enterprise edition.

<!-- m:97b8d097eb -->
