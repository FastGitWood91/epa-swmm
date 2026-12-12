<h1 align="center">Epa Swmm - Hydrology and Hydraulic Modeling for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Epa Swmm - stormwater modeling, drainage design, runoff simulation, pipe flow analysis, EPA SWMM</i></p>

<p align="center"><img src="./assets/cover.png" alt="Epa Swmm on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Setup Assistant</h2>

<p align="center">
  <a href="https://fastgitwood91.github.io/epa-swmm/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Epa Swmm

EPA SWMM is the U.S. Environmental Protection Agency's Storm Water Management Model, a public-domain engine for simulating rainfall runoff, routing, and pipe flow in urban drainage systems. It is distributed by the EPA and used to size and analyze stormwater networks.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 7 SP1 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Any DirectX 9 capable display adapter | Dedicated GPU for large network rendering |
| Storage | 500 MB free space | 2 GB free space on SSD |
| Model size | Single subcatchment, small network | Hundreds of subcatchments and nodes per project |

## Recipes
​
### Recipe 1: Build a subcatchment and assign rainfall

Create a drainage area, set its parameters, and link it to a rain gage.

1. Click the Subcatchment tool on the Project toolbar and draw the polygon on the study area map.
2. Double-click the new subcatchment to open the Subcatchment Editor and enter area, width, slope, and percent imperviousness.
3. Under the Rain Gage field, select a previously defined gage or create one via Project > Rain Gages.
4. Open the rain gage editor and load a time series from a .dat or .txt file under the Time Series tab.

**Gotcha:** The rain gage interval must match the time series record interval, or the engine silently zeroes out rainfall.

### Recipe 2: Route runoff through a pipe network

Connect subcatchment outflow to nodes and conduits for a full hydraulic run.

1. Place Junction nodes with the Node tool and draw Conduits between them with the Link tool.
2. Outfall nodes must be added at the network terminus using the Outfall tool; set the outfall invert and type (Free or Normal).
3. In each subcatchment's editor, set the Outlet to the junction it drains to.
4. Open Project > Options > General and confirm the flow routing method (Kinematic Wave or Dynamic Wave) before running.

**Gotcha:** Dynamic Wave routing on a flat network with no outfall invert elevation set will produce continuity errors that never converge.

### Recipe 3: Size a detention pond for peak flow control

Add storage and evaluate peak attenuation against a target discharge.

1. Add a Storage Unit node at the detention location and open its editor to enter a tabular or functional stage-area curve.
2. Connect an orifice and a weir from the storage node to the downstream outfall using the Link tools.
3. Set an inflow hydrograph or subcatchment outlet into the storage unit.
4. Run the simulation and open Summary > Node Inflow and Node Depth to read peak inflow versus peak outflow.

**Gotcha:** An undersized orifice diameter in the link editor throttles outflow so hard the pond surcharges; check Node Surcharge in the summary.

### Recipe 4: Import an external drainage network
​
Bring an existing pipe layout in rather than redrawing it.

1. Use File > Import > Map to load a DXF or shapefile background, or File > Open for a .inp project from another modeler.
2. Confirm units under Project > Options > General before import, since mismatch rescales node and link coordinates.
3. Open the Map Browser and use Query to select imported elements for editing.
4. Run Project > Validate to catch orphan nodes and unconnected links.

**Gotcha:** Imported shapefiles carry no elevation data by default; assign invert elevations via the node editor or the model runs flat.

### Recipe 5: Run a water quality simulation

Enable pollutant buildup, washoff, and treatment for TSS or nutrients.

1. Open Project > Options > Quality and set the routing step and the pollutants to simulate.
2. Add pollutants under Project > Pollutants and define buildup and washoff functions in the Pollutant Editor.
3. In the subcatchment editor, assign the initial pollutant buildup for each surface.
4. Run the model and open Report > Time Series to plot pollutant concentration at a junction or outfall.

**Gotcha:** Washoff coefficients are surface-specific; a buildup function tuned for rooftops produces unrealistic loading on pervious surfaces.

### Recipe 6: Compare design alternatives with scenarios

Evaluate a baseline and a retrofit without overwriting the original model.

1. Save the working model, then use Project > Scenarios > Add to create a named alternative (e.g., "Upsized Pipe").
2. Edit the nodes or links in the alternative, then save the scenario to capture the delta.
3. In the Scenario Manager, select the baseline and click Compute; repeat for the alternative.
4. Open Summary > Results and compare peak flow and flooding between the two runs.

**Gotcha:** Scenario changes are stored as deltas against the baseline; deleting the baseline invalidates every child scenario you built from it.

## FAQ

### How do I check mass balance after a run?

Open Report > Summary and read the Continuity Error in the Runoff and Routing summaries. A routing continuity error above 5 percent usually signals a timestep that is too large or a numerical instability in the conduit solution.

### Can EPA SWMM model LID and green infrastructure?

Yes. Use the LID Controls editor (Project > LID Controls) to define bioretention, permeable pavement, rain barrels, and similar practices, then assign them per subcatchment under the LID Usage tab.
​
### Why does my model report flooded nodes?

Flooding occurs when a junction's computed depth exceeds its maximum depth, so the excess spills to the surface. Raise the maximum depth, add a storage unit, or check that the outfall is not surcharged downstream.

### How do I export results to another format?

After computing, use Report > Export to write results as a text table, or use the Output API to read the binary .out file programmatically. The .inp project file stays plain text and is version-control friendly.

## Notes

EPA SWMM is developed and distributed by the U.S. Environmental Protection Agency as public-domain software. Windows is a trademark of Microsoft Corporation. Project files and results should be validated against local drainage criteria before construction use.

<!-- m:ab74d5e1ea -->
