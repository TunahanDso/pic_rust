# Proteus measurement studio / Ölçüm stüdyosu

The official Proteus Graph menu provides Export Graph Data:
https://www.labcenter.com/documentation/mergedProjects/VSM%20Simulation%20Manual/GRAPH_BASED_SIMULATION/The_Graph_Window.htm

RS Code accepts a normalized UTF-8 numeric delimited table with a single header, time in column 1, and 1–16 signal columns. Choose comma, semicolon or tab and the time unit explicitly. Decimal comma is supported for non-comma delimiters. No inference from a column label. Native Proteus versions can export different formats; if necessary normalize the export into this layout, retaining the actual units. Do not import FFT/frequency sweep tables as time. Maximum 8 MiB / 100000 samples. Nonfinite data, missing cells, malformed rows or decreasing timestamps are rejected. Equal timestamps are retained.

Example synthetic fixture (not a real Proteus measurement):
```csv
time,RC1,Vout
0,0,0
0.001,1,5
0.002,0,0
```

Select a channel and time window. Min/max envelope preserves extrema at display resolution; the plot is not an analog reconstruction. Mean and RMS are sample-weighted. A/B cursors show time separation; reciprocal of that separation is not an automatic frequency estimate. Copy the measurement summary. Imported traces are offline snapshots, not live simulator telemetry or physical measurements.

Project links: Save project link writes proteus/link.json with external absolute reference paths. Moving computers may require reselecting files. No executable path, window identity or approval is persisted; no automatic launch or file modification. New project scaffold includes proteus/README.md.

Qualification still required: real Proteus export file, installed version UI Automation behavior, actual project save and simulation results. No automatic component placement, wiring, or live streaming implemented.
