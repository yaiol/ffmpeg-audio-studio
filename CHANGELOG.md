# Changelog

## 2.0.5 — 2026-12-26

- Batch has templates: save the panel's choices under a name and pick them all at once, managed in the new Templates tab of Settings
- A choice changed in the Batch panel now applies at once to the selected files, or to every file not queued or running when none is selected
- A destination's name pattern can use the name of the folder the source file is in
- Settings can be exported to a file and imported back, effect favourites included
- The app reopens on Work or Batch, whichever was on screen last
- Stop takes the place of Encode while a run is going
- The player's close button is at the right of its title
- Settings, General has one order: language, theme, log, news, then export and import
- Settings descriptions use the full width of the window
- The Tags icon is a tag instead of an eraser
- The status line at the bottom is slimmer and keeps its height when empty
- The Windows installer says when the app is open instead of finishing without replacing it

## 2.0.4 — 2026-11-22

- The Windows installer asks whether to install for all users or only for you; only for you needs no administrator rights
- An install for all users removes the shortcuts and the uninstall entry a previous per-user install left behind
- The app's own Settings tabs have the same width as General and About
- In an effect's colour field, the swatch no longer keeps its highlight ring after the picker closes
- Drop-down panels and the colour picker open above the whole window instead of inside the panel that holds them

## 2.0.3 — 2026-11-15

- The button that starts the run is now a highlighted text button, Encode, in both views; the play icon is kept for playing a finished file
- A converted row shows two buttons in place of the "Done" badge: play and show the file in its folder
- Play opens a player inside the app, never a program of the system: it has previous and next file, stop, and close, and goes on to the next converted file when one ends; it sits above the file list in both views until it is closed
- The preview bar uses one icon set: a bracket is the cut (set start, go to start, go to end, set end, clear the cut) and a bar is the file
- The number of conversions at once is a one-character drop-down
- The two panels no longer draw over each other when the window is narrow: what does not fit is clipped
- The waveform follows a window resize smoothly instead of lagging with dark zones

## 2.0.2 — 2026-11-13

- When a newer version is out, a button stays in the title bar after GitHub, also after the new-version card was closed or hidden with "Don't show again"; a click reopens the card
- A News button appears in the title bar while yaiol has an announcement for the app; it reopens the announcements, the hidden ones included
- Unticking "Don't show again" on a reopened card makes it open at launch again
- A file named when the app is started (another program opening a file in it) is added to the Studio's list
- The volume slider and the effect sliders share one look
- The Settings tooltip reads "Settings", and the About line and the package description say what the app is in one sentence

## 2.0.1 — 2026-11-13

- The window has its own title bar in place of the system's: the app icon, then Settings, Help and GitHub, the name and version in the middle, and minimize, maximize and close at the end
- Settings, Help and GitHub moved from the header of each view to the title bar; the header keeps the view switch and the file actions
- On Windows the title bar takes the system's title-bar colour while the window is active, and a right-click on it (or a click on its icon) opens the system's window menu
- The window buttons have tooltips in all 52 languages
- The ffmpeg manifest is read from https://apps.yaiol.com/data/ffmpeg.json
- Update the README and its screenshot

## 2.0.0 — 2026-11-06

- The app is renamed FFmpeg Audio Studio (it was Audio Converter); the installer, the Start menu entry and the settings folder carry the new name
- A work view opens first: one file at a time, with its waveform above a short file list, real playback with the effects applied, volume and mute, step buttons, and a cut set with the `[` and `]` marks; a button switches to the batch view, which keeps converting many files
- A fade in and a fade out are set by dragging a handle on the waveform or typing the seconds
- Drawers for the sound's channels, equaliser, compressor and level replace long forms; the equaliser and the compressor are drawn as graphs
- The work view lists the standard sound effects as rows with a switch, and the rest are added from a menu; the effects list is renamed Audio Effects
- Channels are now an effect (swap left and right, one side on both, mix to mono, mix down to stereo) instead of a preset setting; presets that had a channel choice are converted automatically
- A panel under the file list shows the exact ffmpeg command for the selected file, with a Copy button
- Settings > ffmpeg lets you choose which effects are always offered
- Number fields can be dragged with the mouse, and the work view's controls are compact

## 1.5.0 — 2026-10-27

- ffmpeg is no longer shipped with the app or taken from the machine's PATH: the app downloads the build yaiol approves into the folder shared by all yaiol apps and checks it first; Settings has a new ffmpeg section with the installed version, the latest version and Update, and a first run without ffmpeg offers Download ffmpeg with a progress readout
- The yac command line reports a clear message when ffmpeg is not installed yet
- The effects are now built from ffmpeg's own filter list, so far more effects are available; the effects menu has an All category and buttons to open or close every effect at once
- Effect fields are generated from each filter's parameters: time and frame-rate fields accept values such as 1:30 or 30000/1001, colours have a picker, files and folders are chosen from a dialog, each field has a reset to default, and an effect can be dragged to change when it runs
- The hand-built effect editors (silence trimming, volume, fades, channels, equaliser, dynamics, tempo and the rest) are replaced by the generated effects
- The effect and ffmpeg texts are updated in all 52 languages

## 1.0.3 — 2026-10-23

- Per-file settings: select one or more files in the list and press Apply to give them the preset, tags setting, effects setting and destination currently chosen in the panel; a file keeps the settings it was given, and the footer shows how many files are selected
- Timed lyrics held in an ID3 SYLT frame (MP3, AIFF, WAV) were silently lost on conversion and now carry over as .lrc text; the tag-cleaning entries gain lyrics options: embed the .lrc file that sits beside the source (same name) as the lyrics, replacing any the source has; choose the frame written (automatic by the text, both, always USLT, always SYLT); remove the times when writing USLT
- A relative destination folder such as convert, ./convert or ../convert is now counted from each source file's own folder, so one entry serves files in many folders; the folder structure is not kept then
- No tag value is lost when a source holds two spellings of one field (PUBLISHER and ORGANIZATION with different values): the second stays as its own free-form field
- A date with a stray carriage return no longer gives an MP3 two year frames
- A newer version now appears as a card in a news dialog instead of a banner strip: the card lists the release notes newer than the running version, links to the download page, and Don't show again hides it until a still newer version is out; occasional yaiol announcements appear in the same dialog, and Settings > General has a new Show news from yaiol switch that turns them off completely (the new-version card is not governed by it); the Display tab is now called General

## 1.0.2 — 2026-10-15

- A command-line program, yac, installed beside the app, converts with the same saved presets, tag settings, effects and destinations as the window (-p, -t, -e, -d, -o, -j, --overwrite, --list, -q); the installer's last page offers, unticked, to add it to your PATH
- The equaliser is now ten vertical sliders with a centre line and a fill, drawn on one scale, instead of ten separate number fields
- The effects menu groups the effects under Time, Level and Sound, each in alphabetical order for the language in use
- In the effects editor a field's title no longer carries its unit: the unit is shown in plain text at the right of the field, in every language, and number fields are only as wide as their largest value needs
- A fade is limited to 9 999 ms, and a longer one saved earlier is shortened
- In a preset, the quality setting is a standard number field with its unit beside it, in steps the format allows, replacing the round knob
- Fixed a debug build of the app opening off screen after a previous session ended with its window minimized (this affects development runs only)

## 1.0.1 — 2026-10-15

- The preset, tags, effects, destination and if-exists choices now sit in a panel at the right of the window, with the number of conversions, Convert and the open-folder button at its foot; the header keeps only the file actions
- The number of conversions at once now stops at the physical cores of the machine, where it used to go up to the logical cores, and a saved higher value is lowered to match
- The built-in destination is now labelled "Source Folder" in all 52 languages
- The window can no longer be made smaller than what its options panel needs, with a width of at least 640

## 1.0.0 — 2026-10-15

- Initial release
