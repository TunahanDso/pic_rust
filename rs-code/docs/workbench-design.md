# TRS Workbench design

## Beta.2.26 workspace

Startup opens Projects, with New, Open and recent projects. Recovery appears when snapshots exist. Getting Started and the tool list remain accessible from Start. The explorer prioritizes source files. Build uses the project when open (F5) and the buffer otherwise (F7). Simulate and Program device use the active target. Circuit opens the supported PIC16F887 project designer. Native compiler errors with source positions link to the corresponding buffer or project file. Selected circuit nets have endpoint rings and pin callouts. The assembly checklist supports choosing the next unchecked net.

## Beta.1.1 history

Design intent: professional engineering desktop, not a dashboard of equal-weight buttons. Native egui, default neutral graphite palette, restrained blue selection, compact typography; no external fonts/assets. Existing themes remain selectable. Primary build and simulation actions stay visible; device actions, project operations, and output utilities are grouped. Source tabs have close control on active tab only; other tabs can be selected then closed. Explorer engineering tools are collapsed by default; all actions remain available in menus. View can hide Explorer/Output; F11 focus behavior unchanged. Successful live checks no longer consume editor height; errors and fixes remain visible. Long path/status text shortened with full hover. Startup nav uses flat rows. Settings font size remains independent of editor font size.

TR: Varsayılan Tunix teması daha nötr, çerçevesiz ikonlar ve sade menülerle düzenlendi. Derleme ve simülasyon görünür; cihaz, proje ve çıktı işlemleri gruplandı. Hata bildirimleri korunur. Diğer araç diyalogları henüz tümden yeniden tasarlanmadı.

Visual acceptance checklist (not yet performed): Windows and Linux; 850×560, 1280×800, 1920×1080; 100/150/200% scaling; TR/EN, light/dark/high contrast; project and loose file; tabs, keyboard focus, compiler errors and go-to/fix, output, programmer safety confirmations, startup recovery. Compare real screenshots before/after and interview users. No claim of pixel-perfect design or full accessibility. This is not a mockup.
