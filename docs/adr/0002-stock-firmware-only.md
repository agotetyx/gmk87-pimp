# Stock firmware only; no custom firmware

The app controls the Keyboard only through the commands its stock firmware already accepts. Custom or patched firmware was researched (Telink B91 SoC; gmk87-mods and rainy75-zmk prove it possible) and rejected: recovery needs opening the case, finding an undocumented single-wire debug pad and a Telink programmer, which is hardware work outside this project. Consequence: the Built-in Clock's look cannot be changed, and anything dynamic on the Screen needs the app open (Live Mode, v2).
