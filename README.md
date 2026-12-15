<h1 align="center">Houdini Indie 20 - Procedural 3D Animation and VFX for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Houdini Indie 20 - procedural 3D animation, node-based geometry, fluid simulation, destruction solvers</i></p>

<p align="center"><img src="./assets/cover.png" alt="Houdini Indie 20 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Get Started on Windows</h2>

<p align="center">
  <a href="https://dustewart.github.io/houdini-indie-20/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Vellum cloth and hair solver preset browser under the Vellum Configure Cloth node, with 14 starter setups for drapes, flags, and character hair.
* Fixed a crash in the DOP network when a Pyro Solver wrote to a sparse volume cache while the timeline scrubbed backward.
* Improved SOP Cook performance on dense Geometry Spreadsheets by caching attribute lookups, cutting cook times on meshes above 2 million points by roughly 18 percent.
* Removed the legacy Fur node from the default shelf tabs; existing .hip files still reference it and it loads without warnings.
* Updated the bundled Python to 3.11.9 and replaced the older Houdini Engine plugin binaries with the 20.0.506 build for Unreal and Unity.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 20.0.506 | 2025-06-18 | Vellum presets, Pyro cache fix, Python 3.11.9 |
| 20.0.480 | 2025-04-29 | Geo spreadsheet speedup, KineFX retarget fix, USD 24.05 |
| 20.0.452 | 2025-03-11 | RBD fracture caching, COP color picker, Alembic exporter fixes |
| 20.0.421 | 2025-01-22 | Solaris light linking updates, hair groom fixes, OCIO bump |
| 20.0.399 | 2024-11-27 | Indie launch build, new rigging shelf tools, Fluid cache changes |

## Core features

* Build geometry procedurally through SOP networks with node-level parameter expressions and channel references.
* Rig characters with KineFX, posing skeletons through the Animation Editor and retargeting between skeletons.
* Simulate fluids, smoke, and fire with the Pyro Solver and Flip Solver in DOP networks.
* Break and shatter geometry with RBD Material Fracture, including Voronoi, single fracture, and impact-based breakup.
* Compose and light scenes in Solaris using USD stages, with the Stage Manager and light linking.
* Import and export .abc, .fbx, .usd, and .obj through the File and File Cache nodes.
* Run VEX and Python inside Parameters, Wrangle SOPs, and the Python Shell for custom operators.
* Render with Karma CPU and XPU or export to external renderers through the Houdini Engine plugin.

## Migration from previous versions

Houdini Indie 20 writes .hip files in a new format that version 19.x cannot open, so keep a 19.x install around if you need to revisit older scenes. The Indie project path moved from `Documents\houdini19.5` to `Documents\houdini20.0`, which means shelves, hotkeys, and custom OTLs will not carry over automatically. The legacy Fur node is no longer on the default shelf, and the old Mantra stand-alone renderer binaries have been dropped in favor of Karma, though existing Mantra nodes still evaluate in scenes that use them.

Before upgrading, copy the whole `Documents\houdini19.5` folder to a backup location. After installing 20.0.506 on Windows, launch Houdini once so it creates `Documents\houdini20.0`, then copy your saved `toolbar`, `hotkeys`, and `otls` folders from the backup into it. For a scene-level check, open a copy of each project in 20.0 and confirm the RBD and Pyro caches before overwriting the originals.

## FAQ

### Does Houdini Indie 20 still require an internet connection for licensing?

Yes. Indie licenses check out against the SideFX license server, so the machine needs network access at launch and every few days while running. Houdini Engine sessions inherit the same check.

### Can Indie 20 files be opened in the commercial Houdini edition?

Yes, commercial Houdini reads Indie .hip files without changes, and a commercial Houdini can save scenes that Indie then uses, provided your license tier allows the node types involved. The reverse direction, commercial files opened in Indie, is blocked.

### What is the commercial output limit on Indie renders?

Indie restricts rendered frames to 1920x1080 and the total render sequence to 4K resolution across the sequence. Karma and Mantra both enforce this at render time, and the batch renderer reports the limit in the log rather than failing silently.

### Did KineFX change enough that older rigs need to be rebuilt?

Most KineFX rigs open and evaluate without edits. Rigs that reference the removed Fur shelf tools or that depend on the 19.5 retarget node parameters should be reviewed, since the retarget node gained new joint mapping inputs that default to off.

## Notes

Houdini, Houdini Indie, KineFX, Solaris, Karma, and SideFX are trademarks of SideFX Software. Windows is a trademark of Microsoft Corporation. Feature availability and version numbers reflect the builds listed above and may differ in later releases.

<!-- m:44343a5ad5 -->

