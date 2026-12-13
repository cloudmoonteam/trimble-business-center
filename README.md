<h1 align="center">Trimble Business Center - Survey Data Processing and CAD Deliverables on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Trimble Business Center - survey data processing, GNSS baseline adjustment, CAD deliverables</i></p>

<p align="center"><img src="./assets/cover.png" alt="Trimble Business Center on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://cloudmoonteam.github.io/trimble-business-center/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Trimble Business Center

Trimble Business Center is Windows desktop software from Trimble for processing field survey and construction data. It imports total station, GNSS, and level observations, runs adjustments, and produces CAD-ready deliverables such as surfaces, alignments, and point exports.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5, 2.5 GHz | Intel Core i7 or better, 3.0 GHz+ |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 compatible, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 20 GB free space | SSD with 50 GB free |
| Data | Trimble ID and license activation | Current software maintenance agreement |

## Recipes

### Recipe 1: Import and review raw GNSS observations

Bring a field job into a project and confirm the observation data before adjustment.

1. Start a new project and set the coordinate system and units under Project Settings.
2. Open the Import pane, select your receiver files (for example .T02 or .DAT), and map the file format.
3. In the Import Report, check point counts, antenna heights, and any rejected records.
4. Open the Points spreadsheet to verify coordinates and point classifications.

**Gotcha:** Antenna height type (vertical, slant, or true vertical) must match how the rod was measured, or every derived position is offset.

### Recipe 2: Run a minimally constrained GNSS baseline adjustment

Compute a network adjustment that fixes one control point to check loop closures.

1. Open the Adjustments tab and choose GNSS Baseline Processing, then run it on the imported vectors.
2. Review baseline residuals and reject any vector with an outlier ratio above your tolerance.
3. Start a Network Adjustment, lock a single known control point, and set the confidence level.
4. Inspect the adjustment report for reference factor and standard error values.

**Gotcha:** Locking more than one control point turns a minimally constrained check into a constrained adjustment and hides real network error.

### Recipe 3: Merge total station and GNSS data into one network

Combine traverse and GNSS observations so both share a single adjusted coordinate set.

1. Import the total station job (.JOB or .RW5) alongside the already processed GNSS vectors.
2. In Project Settings, confirm the same datum and geoid model apply to both data sets.
3. Add the traverse observations to the Network Adjustment and include the GNSS vectors.
4. Run the combined adjustment and review the chi-square test and error ellipses.

**Gotcha:** Mixing horizontal and vertical datum transformations from different geoid models will produce vertical misclosures that look like observation blunders.

### Recipe 4: Build a surface from imported point and breakline data

Create a triangulated surface for volume and contour deliverables.

1. Import survey points or a point cloud, then open Surface Creation from the Surfaces menu.
2. Select the point layer plus any breakline and boundary features.
3. Set the triangulation method and apply a boundary so the surface does not extrapolate.
4. Use Surface Analysis to generate contours and spot elevations.

**Gotcha:** Breaklines that cross or duplicate vertices break the triangulation silently, so run a geometry check before creating the surface.
​
### Recipe 5: Export CAD-ready linework and points

Send adjusted data out in a format your drafting team can open directly.

1. Open the Export pane and pick your target format, such as LandXML, DWG, or a custom ASCII point file.
2. Choose the feature codes and layers to include, and set the point label style.
3. Confirm the output coordinate system and units match the recipient's project.
4. Run the export and open the result in a CAD viewer to validate layers and geometry.

**Gotcha:** Feature code and description keys are applied at export, so a missing code library leaves linework unlinked and points unlabeled.

### Recipe 6: Prepare a stakeout report for the field crew

Generate a set of points and alignments formatted for field stakeout.

1. Open the Stakeout or Field Data export option and select the points and alignments to stake.
2. Choose the target data collector format your crew uses, such as a Trimble .dc or .job file.
3. Set the tolerance and reporting options, including cut/fill and station/offset output.
4. Write the file to a folder your field device can sync, then confirm the file loads on the controller.

**Gotcha:** Stakeout offsets are computed from the project coordinate system, so a mismatched scale factor puts every stakeout point in the wrong place.

## FAQ

### How do I resolve a failed GNSS baseline in Trimble Business Center?

Recheck the observation duration and satellite geometry first, then reprocess short baselines and inspect cycle slips. Rejecting a single bad vector often restores the whole adjustment.

### Can I work with data from non-Trimble total stations?

Yes, through the generic import formats such as RW5, JobXML, and ASCII observation files. Confirm the field format maps correctly before adjusting.

### Where are geoid and coordinate system files stored?

They are installed with the coordinate system database under the Trimble program data folder. Update the coordinate system database when you install a newer release.

### Does Trimble Business Center handle point clouds from scanning?

It imports point cloud formats and can classify, thin, and use them for surface creation, though very large clouds need extra RAM and storage.
​
## Notes

Trimble Business Center is a product of Trimble Inc. This page describes workflow tasks for users of the software. Trimble and related marks are trademarks of Trimble Inc. System requirements and feature availability vary by release and license tier.

<!-- m:e047884b34 -->

