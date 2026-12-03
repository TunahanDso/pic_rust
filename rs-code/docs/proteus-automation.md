# Proteus Automation (experimental)

Windows only. Select installed PDS.exe and the existing PDSPRJ. Open via documented PDS.exe project argument. Scan windows and enter the exact main title; confirm the selected window belongs to this file. The script checks executable path, exact title, unique process, enabled main window and foreground before dispatching F12/Pause/Shift+Pause/Ctrl+S. Dispatch is not proof of execution or save. Never use with multiple same-named projects or open unrelated dialogs. Windows focus restrictions or UIA access can block automation.

For component editing, stop simulation, open the intended MCU Edit Component dialog, enter exact dialog title, inspect accessible ValuePattern fields, specify unique AutomationIds (Program File and optional clock in Hz). Current HEX is checked against the build in RS Code. The script sets and reads back values; it does not click OK. Review and accept in Proteus. Use the explicit backup and save button, then check actual file and simulation in Proteus. Backups are separate .pdsbak copies and never overwrite. If UI Automation is unsupported by the installed version, use manual Program File assignment and clock. No undocumented binary format writes, no circuit placement, no automatic save result claims. No physical device operation.

References:
- https://www.labcenter.com/documentation/mergedProjects/PCB%20Layout%20Manual/GENERAL_CONCEPTS/Filing_Commands.htm
- https://www.labcenter.com/documentation/mergedProjects/VSM%20Simulation%20Manual/INTERACTIVE_SIMULATION/Basic_Skills.htm
- https://www.labcenter.com/documentation/mergedProjects/VSM%20Studio/Content/Firmware_Development.htm

Qualification: actual licensed Proteus 8/9 Windows installation, exact title detection, UIA exposed fields, HEX assignment/readback, manual acceptance, backup+save, reopening and confirming property values, F12/Pause/Stop visual behavior. None of these native UI operations have been physically verified in this environment.
