# GMK87 Configurator

A desktop app for configuring a Zuoya GMK87 keyboard's lighting, screen and clock, as a replacement for the vendor's Windows-only "Image Custom Tool".

## Device

**Keyboard**:
The physical Zuoya GMK87, connected by cable.
_Avoid_: device (when the receiver could be meant), board

**Receiver**:
The 2.4 GHz USB dongle that relays the Keyboard wirelessly; it reports its own product ID and name.
_Avoid_: dongle, wireless keyboard

**Vendor Channel**:
The Keyboard's proprietary control interface, used for lighting, the Screen and the clock.
_Avoid_: config interface, interface 3

**VIA Channel**:
The Keyboard's standard VIA interface, used for key layout.
_Avoid_: raw HID, QMK interface

## Settings

**Settings Block**:
The 64-byte record holding all lighting, Screen Source, frame delay and clock settings; it is always read, changed and written back as a whole.
_Avoid_: config frame, lighting frame, config

**Key Lighting**:
The per-key RGB lighting, set by choosing one of the Keyboard's built-in effects plus its brightness, speed, direction and colour.
_Avoid_: underglow, RGB, backlight

**Effect**:
One of the Keyboard's 19 built-in Key Lighting animations, either Reactive or Ambient (or Off).
_Avoid_: pattern, mode (Logo Bar modes are separate), preset

**Reactive Effect**:
An Effect whose lights respond to typing: Slowly Off, Stone, Laser, Trigger Colour, Centre Spread.
_Avoid_: interactive, typing effect

**Ambient Effect**:
An Effect that animates on its own, whatever you type.
_Avoid_: non-reactive, passive, static (Light is just one Ambient Effect)

**Logo Bar**:
The three-LED light strip separate from the keys, with its own mode, brightness and colour preset. Its brightness doesn't apply in the fixed-colour mode.
_Avoid_: Big LED, LED, indicator

## Screen

**Screen**:
The 240×135 colour display on the Keyboard.
_Avoid_: LCD, TFT, display

**Slot**:
One of the two stored animations on the Keyboard; each holds one or more Frames.
_Avoid_: image, picture, bank

**Frame**:
A single 240×135 image within a Slot.
_Avoid_: picture, image

**Built-in Clock**:
The Keyboard's own status screen (time, date, weekday, battery, connection mode, volume, temperature), drawn by the Keyboard itself; its look cannot be changed from the app.
_Avoid_: clock mode, time screen

**Screen Source**:
Which thing the Screen currently shows: the Built-in Clock, Slot 1 or Slot 2.
_Avoid_: display mode, show image

**Boot Animation**:
The 34-frame animation the Keyboard plays at power-on, stored separately from the Slots.
_Avoid_: intro, splash

**Clock Face Assets**:
The artwork (background, digits, month names, icons) the Built-in Clock is drawn from, stored on the Keyboard.
_Avoid_: clock theme, clock skin

**Upload**:
Replacing the contents of both Slots at once; it always erases what was there.
_Avoid_: sync, flash, send image

## Keys

**Keymap**:
The assignment of a function to every key position on each of the Keyboard's four Layers.
_Avoid_: layout (that means the physical key arrangement), bindings

**Layer**:
One of four complete Keymaps, switched between with the Fn key or a Layer key.
_Avoid_: profile, page

**Keycode**:
The function assigned to one key position on one Layer: a normal key, a media key, a Layer key or one of the Keyboard's own special keys.
_Avoid_: binding, mapping, action

**Fn Key**:
The key that reaches Layer 1, where the Keyboard's own controls live (connection mode, lighting); the app won't remove the last one without confirmation.

**Locked Key**:
A key position the app never changes, because it holds a key the app never writes: the bootloader key (Fn+Space on the factory Keymap) or the VIA protocol switch (Fn+(4,13) on the owner's Keymap).
_Avoid_: protected key, reserved key
_Avoid_: function key (that means F1–F12), MO(1)

**Original Keymap**:
The copy of all four Layers the app saves the first time it reads a Keyboard, used by Reset to original.
_Avoid_: factory keymap, default keymap

**Pending Change**:
A Keycode picked in the app but not yet written to the Keyboard; written only when the user presses Apply.
_Avoid_: draft, unsaved key

**Key Tester**:
A view of the whole Keyboard that lights up each key as it is pressed, so the user can check keys and remaps; it only listens to typing and sends nothing to the Keyboard.
_Avoid_: playground, key test mode

## Connection

**Connection Mode**:
How the Keyboard is currently linked to the computer: Cable, 2.4 GHz (through the Receiver) or Bluetooth.
_Avoid_: transport, wired/wireless mode

## Designs

**Design**:
A user-made screen composition (one or more Frames) saved in the app, ready to be put into a Slot.
_Avoid_: widget, image, layout, theme

**Library**:
The app's collection of Designs; it can hold any number, while the Keyboard holds only two at a time.
_Avoid_: slots, gallery

**Live Mode**:
An opt-in mode where the open app keeps re-uploading a Slot with fresh content (clock style, meetings, weather); it stops when the app quits.
_Avoid_: background mode, live widgets, streaming
