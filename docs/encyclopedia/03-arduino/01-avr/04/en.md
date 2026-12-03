# Chip erase via ISP

Chip erase over USBasp and ISP clears the application and bootloader. EEPROM preservation depends on EESAVE.

<!-- practical-notes -->

Restore the bootloader before uploading over serial again. Inspect the avrdude result before disconnecting the target.
