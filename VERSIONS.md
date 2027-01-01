# Versions

Each release gets the next version number. Newest first.

## v1.5.2 (not released yet)

* **Shift draws a level or an upright line** with **Line (L)** and, for each part, with **Polyline / pen (P)** (baseCreator v4.1.1): level when the pointer has gone further to the left or the right, upright when it has gone further up or down. Without Shift nothing changes.
* **A shape is taken hold of by its line** (baseCreator v4.1.2): inside it the pointer is the ordinary one and a drag draws the selection rectangle, so what lies in a big frame can be selected without moving the frame. Pictures and letters are still dragged from anywhere on them, and a click inside a shape selects it as before. A selection rectangle drawn to the left takes what it touches, no longer the frame it is drawn in.
* **One element at a time** makes a drawing that was grouped as a whole part by part (baseCreator v4.1.3): a group inside a group is an element of its own, and so is a shape that lies in the big group only. Before, the outermost group was one element, so the option changed nothing in such a drawing. What lies inside another part is made before it, the frame round the parts last, and shapes that make a hole in one another stay together.

## v1.5.1

* **One copy of the program at a time** (baseCreator v4.1.0): started again while it runs, also by opening a project from the file browser, the program opens the project in the window that is already there and brings it to the front. Two copies used to write over each other's settings and recovery files. The other programs still run side by side with it.
* **Refresh** of the preview (shown when the project has changed since) is a big green button at the top right, over the navigation cube. The picture stays where it is when the button comes and goes.
* **The controls of the animation fit a narrow preview** (beside the drawing, for example): the slider gets shorter, and the picture is not cut off at the right edge any more.
* Newer libraries: i_overlay, flate2, ureq.

## v1.5.0

* **The times of a running job in the status bar** (#310; baseCreator v4.0.7): beside the progress bar there is how long the job has run and about how long it still takes. The time left counts the waits and the speeding up of the machine, follows the pace it really keeps (a changed speed override too), and stands still during a pause.
* **The place of the pen on the work area** (#310): while the plotter is connected, a mark shows where the pen is: a red dot with the pen on the paper, a blue ring with the pen up, orange when the plotter does not tell. During a job it is in the preview of the plot too.
* **Slower on short lines** (**Layers**, under **Speed**; off by default): lines shorter than a length you choose get a speed of their own, so small letters and details come out cleaner. The whole line counts, so a long curve keeps the speed of the layer. (#310)
* **The program starts on Windows without OpenGL 2** (baseCreator v4.0.8): on a virtual machine, a remote desktop or a computer with only the basic display driver it used to end at once without a word. The window is then drawn with DirectX 12, which comes with Windows. When neither works, a message says so.

## v1.4.9

* **Layers tab:** under **Drawing** a hint says that **Toolpaths** above the work area shows the lines of the fill, the centre line or the picture on the work area. It is shown for these ways of drawing while the toolpaths are off.
* **The progress of a job in the status bar**: while a job runs or is paused, the bar at the bottom of the window shows a progress bar with the percentage, on every tab, as LightCreator does.
* **Objects beside the work area are seen on a dark background** (baseCreator v4.0.6): a black line on a nearly black space around the work area was hardly seen. There, a colour that does not stand out is drawn lighter; on the work area the objects keep the colours of their layers, and an object across the edge has each part in the colour for its background. The colours of the layers do not change.

## v1.4.8

* **Centre line, a new way of drawing a layer** (#301): the pen draws one line along the middle of the smaller width of every closed shape, so text in any font is drawn with single strokes instead of its outlines. Choose it in **Layers → Drawing**. Where strokes meet, as in a **T**, they stay straight; dots are drawn as dots; open lines stay as they are.
* **The name of the selected layer can be read in every colour scheme** (baseCreator v4.0.5): it was written in the accent colour on a fill of the same colour, red on red for example. The colour of a layer has a line round it now, so a dark one is seen on a dark panel.

## v1.4.7

* **The connection over USB is not lost any more when a line takes a moment to go out** (Windows; baseCreator v4.0.4): a line had only 5 ms to be handed to the port, and when the driver needed longer the program took it for a lost connection, connected again and the job was gone (#303). Now a line has up to 3 seconds. When a connection really is lost, the console says why.

## v1.4.6

* **Mirror image in the product preview** (baseCreator v4.0.2; the plugin of T-shirts and hoodies): the objects are shown turned over left to right, as a drawing cut mirrored for a heat press comes out on the garment. It is on in a new preview and can be switched off in the left column. In a project whose preview was arranged before, it is off, so the arrangement stays as it was.
* **Bags, mugs and bottles in the product preview**: version 1.1.0 of the plugin, now called *T-shirts, bags, mugs and bottles* (**Settings → Plugins…** offers the update), has tote, drawstring and paper bags, four mugs, and thermal, sports, wine and beer bottles, in true size; mugs and bottles also with the surface round them unrolled. The sizes of small products are written with the millimetres (baseCreator v4.0.3).

## v1.4.5

* **Snap to grid takes the secondary grid too** (baseCreator v4.0.1): when it is switched on, objects, nodes and drawn points jump to the nearest line of either grid, not only of the main one. It works at every zoom, also where the secondary grid is not drawn (200 % and less).

## v1.4.4

* **The title bar of every window is in the colour of the scheme** (baseCreator v4.0.0): *Round corners*, *Program options*, *Online clipart* and all the others, also the questions about saving and closing, which now have a cross and can be moved, and the window of a project of another program (it was yellow). The title and the cross are black or white, whichever reads better on the colour. The red window of a machine alarm stays red.

## v1.4.3

* **Rounded corners that can be changed later** (baseCreator v3.9.8): a shape remembers its sharp corners, so the radius can be set again as often as one likes, also after the shape was moved, scaled or saved, and 0 brings back what was there (a rectangle, a text). Drag the **round handle inside a corner** of a selected shape (Shift: steps of 1 mm, double click: sharp corners), use the slider **Round corners in Properties** (for several shapes, groups and texts too) or *Shape operations → Round corners…*.
* **Corners between curves are rounded too**: letters, traced pictures, hearts, shapes bent into an arc. The rounding and the arc can each be changed or taken away without the other.
* **Fixed: Online clipart stopped after the first search** (baseCreator v3.9.9), with every picture waiting for ever, because the picture service refuses too many requests. The pictures now come many at a time and only once; when the service still wants a pause, the window says so and goes on by itself, and what could not be loaded has a button **Try again**. The pictures also no longer stand in a slanting line while they load.
* **Fixed: a shape that looks closed was not filled** (baseCreator v3.9.9), such as the ring of the "power" clipart: many pictures leave out the sign that closes a line. Objects already in your projects are filled too.
* **A clipart of several parts is placed as a group** (baseCreator v3.9.9): every line is an object of its own, and a hole stays a hole.

## v1.4.2

* Updated libraries (baseCreator v3.9.7): the one that joins, cuts and offsets shapes (i_overlay 9.4.0), the macOS menu bar (muda 0.22.3) and the Windows system calls (windows-sys 0.101). Nothing changes in how the program is used.

## v1.4.1

* **Bold and italic in every font** (baseCreator v3.9.5): a font without a bold or an italic face of its own (Arial Black, a font of one face) gets its letters made thicker or slanted by 12°, as in other programs; before, *Bold* and *Italic* changed nothing in it. A bold letter takes as much more room as it got thicker, and a notch narrower than the extra thickness closes, as in a real bold. A text with *Bold* or *Italic* ticked in such a font looks different now and is a little wider.
* **A selection in the photo editor** (baseCreator v3.9.6): in *Edit image…* the new tool **Select area** marks a part of the picture with a drag, and the brush, the eraser, the clone stamp and the fill then work only inside it. **Cut out** (Ctrl+X) puts the part into the clipboard and leaves white in its place, **Copy** (Ctrl+C) only puts it there, **Delete** makes it white, **Escape** drops the selection. **Paste as a new picture** (Ctrl+V) puts the picture of the clipboard on the page as a picture of its own: a part copied in the editor lands exactly where it lay. **Crop to selection** keeps only the selected part; with **Apply** the picture on the page becomes that part, in the same place.
* **Fixed**: while the photo editor was open, Delete and the arrows acted on the drawing, so Delete could take away the picture being edited (baseCreator v3.9.6).

## v1.4.0

* **Newer window library** (baseCreator v3.9.4): egui and eframe 0.38.1, with faster text where font sizes are mixed and fixes for screenshots, and the ZIP library 9.10.0 with small fixes for reading archives.

## v1.3.9

* **Asked before a job when objects lie beside the work area** (baseCreator v3.8.9): START (also from a pendant or gamepad, and Start from line…) does not start at once any more when some objects lie beside the work area. A window says how many and asks: **Continue** (green) starts the job, **Cancel** (blue) goes back to the project. With *Do not show again in this session* ticked, **Continue** also starts the next jobs of this project without asking, until it is opened again.
* **The note about those objects can be kept away**: the note shown with the preview and the G-code has *Do not show again in this session* too. Ticked, it does not come back for this project until the project is opened again.
* **An arc left or right too** (baseCreator v3.9.0): beside the round handle under the selection there is one at its right side, which bends the selection left or right. Both arcs are there together, each with its own angle (↕ and ↔ in *Properties*, two rows in *Bend into an arc…*), and changing one leaves the other as it is. The handles turn with a turned text.
* **A short text or a column of letters bent into an arc** is not squeezed to nothing or blown up any more, and can be bent much further (baseCreator v3.9.0).
* **A text cut into pieces** (baseCreator v3.8.9): a right click on a text offers *Split into lines*, *Split into words* and *Split into letters*. Each piece becomes a text of its own in the same place, with the same font, layer and group; spaces and line ends are left out, and the letters of a bent text follow its arc.
* **Nest into the area** is also in *Arrange* in the menu of the right button (baseCreator v3.8.9).
* **Trace image draws a smooth line** (baseCreator v3.9.1): the outline runs where the greys at an edge say it is, between the pixels, so slanted and round edges have no steps any more, with sharp corners left sharp. **Smoothing** takes out what ripples are left (0 turns it off), and **Auto** puts the threshold halfway between the background and the shapes. The preview of a big picture is that of the result now.
* **Trace image makes a group** (baseCreator v3.9.2): every closed line is an object of its own, and *Ungroup* sets them free. A hole stays a hole in the print, in *Convert to image*, in the product preview and in the offset.
* **The settings of the jog buttons are off while a job runs** (baseCreator v3.9.3), like the buttons themselves: the step, *Hold to move*, *Keyboard* and the speed. The work position cannot be typed and the coordinate system (G54…G59) cannot be changed in the middle of a job any more. At a pause for a change all of them work.

## v1.3.8

* **A closed tab comes back to its place** (baseCreator v3.8.8): the camera view, the preview, the G-code and the product preview open again in the pane (or the window) they were closed in, also when that pane went away with them, and the pane has its size again. Before, they opened in the pane used last. The program remembers this after it is closed too; *View → Single view* forgets it.

## v1.3.7

* **The program is no longer closed by the system after hours with the camera on** (baseCreator v3.8.7): with the screen off, or the window minimised or covered, the pictures of the camera piled up in the memory (tens of gigabytes after an hour) until the system ended the program, also in the middle of a job. Now only the newest picture waits. All earlier versions have this fault.
* **The work goes on with the screen off**: photos, the time-lapse and videos, stops for a photo, connecting again, the web page with its STOP and the automatic saving did not go on while the window was not drawn. A program that is asked to close then, with unsaved work, stays and asks.
* **Text is typed on the work area**: a click with the text tool puts a blinking cursor there, without the word *Text* to type over, and the letters appear where it stands. When the last letter is taken away, the cursor waits for new ones; a text left without letters goes when another tool is chosen. A click between the letters moves the cursor, a drag selects them, a double click with the select tool opens a text again. The *Properties* tab still has the font and all the rest, also before the first letter. (baseCreator v3.8.6)
* **Dragging, turning and sizing are smooth**: objects with many curves, whole groups and big projects follow the pointer three to four times faster, and the view moves and zooms faster too. The automatic saving and the web server no longer break into a drag. A great many small objects selected at once have thin plain frames instead of dashed ones.
* **Anything can be bent into an arc, and smoothly**: a selected text, shape, picture or group has a round handle under it. Drag it up for an arch or down for a smile; the work area shows the result and the angle while you drag (*Shift*: steps of 15°, *Esc*: back, double click: straight). *Properties* has an *Arc* slider for everything, not only for a text. The project keeps what the objects were before: their arc can be changed later, also after moving, turning or saving, and 0° brings the original objects back. Pictures can be bent too, also in the window *Bend into an arc…*. (baseCreator v3.8.5)
* **Curves look round**: a long gentle curve was drawn on the work area as a polygon. What is exported or sent to the machine was right.

## v1.3.6

* **The selection frame no longer sticks to the pointer** (baseCreator v3.8.2): when the mouse button was let go outside the window, the program took it for still pressed, and the frame, an object or a slider followed the pointer with nothing pressed (Windows and macOS).
* **The computer stays awake while a job is sent**: it does not go to sleep by itself until the machine has done the job, also while the job waits at a pause. The screen may still go dark, and closing the lid of a laptop still puts it to sleep.
* **Saving to the file of the project goes on in the background**, also the automatic saving: the window does not wait for it, and you are told only when it fails. The project counts as saved when the file is written; closing a tab or the program waits for that.
* **The Groups tab comes forward by itself** when a group is selected or made; when it is deselected, the tab that was shown before comes back.
* **Nesting turns the shapes by any angle** when more of them fit so: in a nesting area and in *Nest shapes…*, where *Turning* has the new choice *Any angle* (on by default). Quarter turns are kept when everything fits with them.
* **Zoom up to 100,000 %** (it was 10,000 %): a millimetre is 2,000 pixels wide. Curves are drawn finer the closer you look, so a circle stays round.
* **Resume is dimmed while a job runs**: it is live only when the job is paused or held (and with a controller that does not tell its state).
* **The password of a camera stays in the program** (baseCreator v3.8.4): the web server no longer gives out the address of a camera that has a user name and a password in it; its page shows the picture of the program instead, while the camera view is open. The zip of diagnostics hides the user name and the password in such an address (`http://user:password@…` and `?user=…&password=…`); until now it held the address as you typed it.

## v1.3.5

* **Groups in groups** (baseCreator v3.8.0): grouping groups keeps them inside the new group, up to 30 one in another, and *Ungroup* takes apart only the group made last: *group 1* and *group 2* put into *group 3* are *group 1* and *group 2* again.
* **Groups tab** in the right panel while a grouped object is selected: the tree of its groups. A click on a group or an object selects only that one on the work area, to move, turn, size and change it inside its group; Ctrl or Shift adds to the selection; a double click or the pencil names a group. An older version opens such a file with the outermost groups only, and loses the tree and the names when it saves.
* **Bend into an arc…** (*Arrange* menu, right bar, right-click menu): bends the selection into an arch or a smile by an angle or a radius, shown on the work area before *Apply*. A text selected alone stays a text, with its *Arc* in Properties next to the font; other shapes and groups are bent together as one piece and become curves. An older version shows a bent text straight.
* **Node edit, key I**: with the pointer on the line the new node comes under the pointer, also when nothing is selected. Beside the line it goes in the middle of the segment, as before.
* **Groups keep their shape when they are aligned**: *Align* and *Centre on each other* move a whole group as one object, also together with other groups and objects; until now *Align* moved every shape inside it. A single group is aligned to the work area. A group with a locked object stays where it is. The grid and circular arrays and *Copy along path…* copy a group as a group.
* **Ctrl+U** (⌘U on a Mac) ungroups too, as Ctrl+Shift+G does.
* **The preview is made only when its tab is opened, gone to or clicked**, not while the project is being changed, also with the preview in a pane beside the drawing. When the project has changed since, a line above the picture says so, with a *Refresh* button; TEST and the switch of the side in the preview make it again too. The *Toolpaths* over the work area follow the drawing as before.
* **The buttons *Preview…* and *Camera view*** bring an open view to the front first when it is behind another tab, in a pane that is not in use or in a window of its own; they close it when it is in front.

## v1.3.4

* The dependencies are up to date (usvg and resvg 0.51, i_overlay 9.3, getrandom, roxmltree; baseCreator v3.7.9).

## v1.3.3

* **Nesting areas** (baseCreator v3.7.6–v3.7.8): a right click on a rectangle offers *Make nesting area*. The rectangle becomes a place to nest shapes in: drawn dashed in green with a pale fill and its name, it is never plotted, framed, exported or printed. *Nest into the area* at the bottom of the right bar (also in *Arrange* and in the right-click menu under *Arrays and nesting*) puts as many of the selected shapes into it as fit, by their real outlines, around what already lies in the area, at the gap and in the turns of *Nest shapes…*; what does not fit stays where it was, selected. The areas are numbered in the order they were made; with several, a window asks which one to fill (the area under the mouse stands out), unless one is selected together with the shapes. The area may be turned; it stays a rectangle (curve, node, boolean and offset commands leave it alone), and a click inside it picks what lies there. The same right click turns it back into a rectangle. An older PenCreator does not know areas and makes such a rectangle as a plain one.
* The dependencies are up to date (serde 1.0.230; baseCreator v3.7.5).

## v1.3.2

* **USB connection to GRBL waits for the board to start** (baseCreator v3.7.4): opening a USB port restarts an Arduino, so the program sends nothing (no soft reset, no status request, no line) until GRBL prints its banner; a board that did not restart gets the soft reset after 3 s, as before. Bytes sent during the bootloader of an Arduino Mega 2560 kept GRBL from starting and the console stayed silent. A network (TCP) connection still sends the soft reset at once.
* **Release DTR after opening the port** (baseCreator v3.7.4): a new choice on the **Connection** page of the device settings (serial port only, off by default) for a board that stays in reset while DTR is set (some Arduino Mega boards on macOS). Leave it off for ESP32 boards (FluidNC, Grbl_ESP32). Thanks to evolentini for finding the problem.
* **The Linux packages describe the program properly** (also in .rpm): the summary of the .deb is one short line (Ubuntu's App Center showed `??` in place of a dash and moved the last word into the description), and the packages bring AppStream data (`/usr/share/metainfo/io.github.michalsarna.pencreator.metainfo.xml`): the software centres (App Center, GNOME Software, KDE Discover) show the licence, the authors, the links and the day of the release of the installed program. The page of a .deb file that is not installed yet still says “unknown”: App Center and PackageKit do not read these fields from a file.

## v1.3.1

* **Tools greyed out when no drawing is in front** (baseCreator v3.7.1): while the preview, the G-code, the camera, the product preview or another tab that is only looked at is in front of the pane used last, the tools on the left, the arrange bar on the right and the colours of the layers are greyed out and do nothing. A click anywhere in a pane (not only on its tab) makes it the pane used last, so a click in a drawing brings the tools back.
* **Zoom buttons in the product preview**: the usual bar in the lower left corner of the picture (zoom in, zoom out, the whole product, with the scale).

## v1.3.0

* **Product preview** (**View → Product preview…**, baseCreator v3.7.0): a tab that shows the drawing on a product from a plugin of a new kind, **product previews**. The official plugin **T-shirts and hoodies** draws a T-shirt, a sweatshirt or a hoodie (with or without a front pocket, or with a zip) in true size from XXS to XXXL, the front and the back side by side, and on request the sleeves, the hood and the sizes. Choose the colour of the garment and of the objects (black on a light garment, white on a dark one, or a colour for each object), drag the objects of the drawing onto the pieces and resize or turn them; the print areas can be shown and an object that sticks out is marked. Where the objects are is saved with the project (one undo step for each move).

## v1.2.9

* **The window of a project of another program** (baseCreator v3.6.3) has a yellow title bar and three big buttons side by side: **Open here** (green), **Open in …** or **Download …** (blue) and **Cancel** (orange). A project created in BaseCreator opens without the window.
* **A click on the line of the selected object swaps its handles** between resizing and turning / slanting, as a click on a handle does.

## v1.2.8

* **egui 0.38** (was 0.37; baseCreator v3.6.2): the newest version of the library that draws the windows, with eframe and egui_extras. The rows of lists and menus are one point further apart.

## v1.2.7

* **TEST beside START** (blue, baseCreator v3.6.1): the job goes to the plotter in the check mode of the controller (`$C` of GRBL): nothing moves, the lines it does not take are reported, and the preview opens and goes on as the controller answers the lines. Moving the slider or pressing Play leaves the preview to you; no job follows the test.

## v1.2.6

* The release uses `softprops/action-gh-release` v3.0.5 (was v3.0.4): a rerun of a release replaces its generated notes instead of adding them twice, and files matched by two patterns are uploaded once. Built with baseCreator v3.6.0.

## v1.2.5

* **The work area counts from the zero of the plotter** (baseCreator v3.5.8, v3.5.9): the rulers, the grid (and snapping to it), the pointer position in the status bar and X and Y in Properties count as the G-code does. With the zero at the front left, 0 is at the bottom left of the work area and Y grows up; with the zero at another corner the numbers to the left of it or below it are negative. X and Y in Properties are the corner of the selection nearest to the zero.
* **Trace outline and Outline frame**, yellow, in the Control tab, as in LightCreator: *Trace outline* moves the pen once round the outline of the drawing (a rubber band round it), *Outline frame* round its box; *From line…* is under them. START, which is greyed out while a job runs, now says why in its tip.

## v1.2.4

* **Program options open at the size that shows all their content** (baseCreator v3.5.7), within the screen, and no longer grow after they opened; a line now stands between the options of projects and the web server.
* **A project of another program says so before it opens** (baseCreator v3.5.6): a `.cre` created in another of the programs (LightCreator, MillCreator, PenCreator, BaseCreator) opens after a window with **Open in …** when that program is installed on the computer, **Download …** (its part of the page of the programs) when it is not, **Open here** and **Cancel**. **Don't show again** switches the window off; **Settings → Program options → Projects of other programs** switches it on again. Recovered unsaved work opens without it.
* **PenCreator is a program of `.cre` files**: the Windows installer registers the project files (the program installed last has them; uninstalling leaves them with another program that has them). On a Mac PenCreator declares the project files and opens a project double-clicked in the Finder, also when it is already running; on macOS and Linux the program takes the files the first time a new version starts.

## v1.2.3

* **The project setup of a new project can be switched off** (baseCreator v3.5.5): **Don't show again** at the bottom of the window, or **Settings → Program options → Project setup**. Off, a new project starts on the work area of the selected machine, as **Skip** leaves it; **File → Project setup…** still opens the window.

## v1.2.2

* **Newer libraries** (baseCreator v3.5.4): i_overlay 9.2.1 (a fix for holes when shapes are joined) and zip 9.9.0.

## v1.2.1

* **A project file shows the icon of the program that created it** (baseCreator v3.5.3): the Finder of a Mac and the file browsers of Linux (the thumbnailer, `pencreator --thumbnail`) show a `.cre` with the icon of LightCreator, MillCreator, PenCreator or BaseCreator, the creator of the project, in place of the picture of its drawing. The picture stays in the file for the start screen. A protected project keeps the icon of the kind of file.

## v1.2.0

* **The project files keep a small picture of their drawing** (baseCreator v3.3.0): the start screen shows it beside the recent projects (and a bigger one over them), the Finder of a Mac shows it as the icon of a saved project, and on Linux the file browsers show it (the packages bring the type of the `.cre` files and a thumbnailer). A protected project keeps its picture inside the encryption.
* **Drawing tools for an AI assistant** (baseCreator v3.3.0): `pencreator --mcp` is a server of the Model Context Protocol that Claude Desktop, Claude Code and other MCP clients start, to make and change drawings and save them as projects. Only the drawing: no tool reaches the machine, no window opens, protected projects are not opened.
* **The MCP server can be switched off** (baseCreator v3.5.0): *Program options*, *MCP server*, under the web server. Off, `pencreator --mcp` does not start, and a server that already runs refuses every tool.

## v1.1.6

* **A text no longer vanishes when another font is chosen** (baseCreator v3.1.0): the letters a font does not have (fonts of one script without Latin letters) come from the fonts of the program, and a font of signs (Wingdings, Webdings, Symbol) gives its signs for the letters typed, as in other programs.
* **The list of fonts shows each font**: beside its name, ABCabc written in that font.
* **The question about saving before closing answers to the keyboard** (baseCreator v3.1.1): **Save** has the frame when it comes, so Enter saves; Tab and Shift+Tab (or the arrows) move the frame through Save, Discard and Cancel, and Escape cancels.

## v1.1.5

* **A project chosen again after Machine › Change device… opens on the new device**: on the start screen, a click on the project that is open already (in the list of recent files or with Open…) did nothing; now it is read again from its file on the device chosen, or, when it has unsaved changes, shown with them on that device.
* **The units are after the fields, not inside them** (baseCreator v3.0.9): mm, mm/min, mm/s, %, ° and the others stand beside the number in the layers, the device settings and everywhere else.
* In the device settings **Export…** is light blue and **Cancel** orange.

## v1.1.4

* **The lines the machine answered with an error are red in the G-code tab** (baseCreator v3.0.8), after a job or a check run (`$C`): the code of the error and what it means beside the line, how many there are and the first one over the text, **Next error** brings them into view one after the other and **Clear the marks** takes them away until the next job.

## v1.1.3

* **The animation of the preview stops when you click away from it**: a click on the drawing beside the preview, in another window of the program or in another program pauses the lasering, milling or drawing being played; the controls of the preview and the list of speeds do not.
* baseCreator v3.0.6.

## v1.1.2

* **The G-code tab in the colours of the colour scheme**: its background is a shade of the scheme and the words of the G-code take the hue of its accent and hues spread from it, always easy to read.
* **Settings → Program options → G-code editor**: the typeface (Noto Sans Mono, JetBrains Mono, IBM Plex Mono or Fira Mono) and the size of the text of the G-code tab, with a sample; the same in every program.
* **Folding**: an arrow by the number of every line that starts a block (a side, an element, a layer, a pass, a shape, a pass of a shape) folds the block to that line, with how many lines it hides; a click there opens it again.
* **The right button on a stage** of the list: **Fold** / **Unfold**, and **Preview**: a window with only that shape on the material of the whole job, as if nothing else were made, with its length of cut and time.
* **Program options with Save and Cancel** at the bottom of the window; the options scroll above them. Cancel puts back what the options were when the window opened; the typeface and size of the G-code editor are taken only when the window is saved or closed.
* **The list of layers**: the name on the left, cut short with … when it does not fit, and the number of shapes in one column on the right.
* **Objects beside the work area are told**: when the preview opens, the G-code is shown or the machine starts, a note at the bottom of the window says how many objects lie wholly beside the work area (or beside the work areas of the sides or faces) and are not in the job, and how many reach beyond its edge.
* baseCreator v3.0.5 (v3.0.1: the window of the preview of one shape keeps its size; it grew up to the height of the screen).

## v1.1.1

* **Comments of the G-code with a semicolon in front**, as LightCreator writes them (`; Layer: Cut`, `M0 ; Change the pen to: red`), in the file and in the G-code tab. What the sending needs of them still goes to the machine: the start of a layer (the photo of the time-lapse after it) and the words of a stop.
* The G-code tab: a little room over its buttons and on their left; the stage that was clicked is the one lit in the list; a click on a stage brings its line exactly to the top, also far down a long program (many thousand lines down, the text stopped a few hundred lines above it); the preview of the G-code always opens at the start of the text.
* baseCreator v2.9.9.

## v1.1.0

* **The G-code tab** (baseCreator v2.9.7): the numbers of the lines on the left (only shown, never in the file), the name of every shape beside its first line (**Shape 1**, **Shape 2**…) and on the right a list of the **Stages** of the G-code: the start, the sides, the layers, the shapes, the stops and the end. A click on one brings its line to the top of the text.
* The question how the G-code of a job on two sides or more faces is shown or saved: the title in the colour of the scheme, a line over the buttons, a green **Preview G-code** and an orange **Cancel**, both bigger.
* baseCreator v2.9.6 (faster offset fills in the shared code).
* **Only what lies on the work area is drawn**: a shape wholly beside the work area is not in the G-code, nor on side B of a two-sided drawing, in a file of its own and in one file for both.
* **The preview shows only what lies on the work area** (the plot and the toolpaths over the work area): a drawing kept beside the work area is never in it and no longer makes the preview slow, and the part of a line that reaches past the edge of the sheet is cut off there. baseCreator v2.9.4.
* The wiki (in English, Polish, Simplified Chinese and Korean) describes the line numbers and the stages of the G-code tab.
* baseCreator v2.9.7.

## v1.0.0

* **Password protection of project files** (baseCreator v2.9.0): in **Project setup**, part **Protection**, an owner password (allows everything) and an optional open password. With the open password the project opens, the preview, G-code and the job work and the material and layer settings can be changed, but the drawing cannot be edited, copied, exported or printed. The file is encrypted (XChaCha20-Poly1305, the key from each password by Argon2id); a protected file asks for its password when it is opened or recovered.
* **Adobe Illustrator import** (baseCreator v2.8.0): the pictures in the file come in as images, a hidden layer is left out, and one Illustrator layer no longer asks how to place it.
* **Protection, after the first tests** (baseCreator v2.9.1): a project opened with the open password can be unlocked with the owner password without opening it again (Project setup, part **Protection**: **Owner password**, **Unlock**; or **Unlock with the owner password…** in the menu of its tab). The menu of a drawing's tab also has **Project information…** and **Project setup…**. A line separates the owner password from the open one, and the open password cannot be typed without an owner password. The password question has a bigger green OK and red Cancel.
* After the last drawing is closed, **Back to the start screen** is on the left (green) and **Close the program** on the right (red).
* A **padlock** before the name of a protected project in its tab (baseCreator v2.9.2).
* The wiki (Project File, in English, Polish, Simplified Chinese and Korean) describes the password protection.
* baseCreator v2.9.3.

## v0.9.10

* **The wiki in Simplified Chinese and Korean** (machine-translated, marked so on every page), linked from the language bar of every page and from the sidebar.
* **Authors in the project file** (baseCreator v2.7.12): the creator keeps the name, the e-mail and the other field; a contributor keeps the name and the e-mail, only the name when the e-mail is the creator's. **Project information** shows the creator's e-mail and other field in rows of their own.
* Dependencies updated (baseCreator v2.7.12 and the newest compatible crates); CI uses the FreeBSD VM action 1.6.0.
* **Eight new languages** (baseCreator v2.7.11): Japanese, Korean, Traditional Chinese, Turkish, Vietnamese, Indonesian, Serbian (Cyrillic) and Bosnian, 38 in all, for the shared texts and the program's own. Simplified Chinese is now named so in the menu. A Korean font (Noto Sans KR, the Hangul letters) is built in. The list of languages scrolls on a short screen.
* **Creator and contributors in the project file** (baseCreator): the first save makes you the creator of a project; anyone else who saves it is added once as a contributor; a save by hand is an edit, at most one a minute for the same person and program (the last 200; automatic saves add none). Each entry has the name, the e-mail and a free text (a company, a website…), the time (UTC) and the program with its version. Set them in **Settings → Program options**, in the **Author** part (**Your name**, **Email**, **Other**); they are the same in LightCreator, MillCreator, PenCreator and BaseCreator. A file without this stays as it was, and older versions keep the record when they save.
* **File → Project information…**: the file (name, folder, size, when it was created and changed), the authors (when the project was created, the creator and the contributors with their e-mail and the rest) and a table of the edits (time, person, program).
* **Program options** in parts separated by lines: the updates, the auto-save, the other options and the author (baseCreator).
* baseCreator v2.7.10.

## v0.9.9

* **FreeBSD** (x86_64): the program builds there and its tests pass (a FreeBSD 15.0 virtual machine in CI); a release has `pencreator-vX.Y.Z-freebsd-x86_64.tar.gz`. It needs `pkg install libudev-devd libxkbcommon mesa-libs ffmpeg` (see Installation). USB cameras do not work there yet (the camera says so); network (IP) cameras do. Libraries nix 0.31.4 and libc 0.2.191 (the older ones do not build on FreeBSD). baseCreator v2.7.7.

## v0.9.8

* **Windows "N" without the Media Feature Pack** (baseCreator): the program starts (Media Foundation, which the camera needs, is loaded only when a camera starts), the list of cameras is empty and the camera says to install the Media Feature Pack (Settings → Optional features). Before, the program did not start at all on such a Windows.
* baseCreator v2.7.6. Libraries: zip 9.6.1, resvg / usvg 0.50.0, i_overlay 9.2.0, ureq 3.5.2.

## v0.9.7

* **Windows: the program starts without the Visual C++ Redistributable** (the C runtime is linked in; before, a Windows without it reported a missing VCRUNTIME140.dll). The release build checks it.
* **RPM packages** for Fedora and openSUSE (x86_64 and ARM64): `pencreator-vX.Y.Z-linux-x86_64.rpm` and `-linux-aarch64.rpm` (`sudo dnf install ./pencreator-*.rpm`), with the menu entry, the icons and ffmpeg. Each one is installed in a Fedora container while the release is built, which must find every library the program and ffmpeg need. The program needs a recent glibc (not RHEL / Alma / Rocky 9).
* Library zip 9.5.1. The build steps use the actions of baseCreator v2.7.1.
* baseCreator v2.7.3.

## v0.9.6

* **The panel of picture styles** (baseCreator): while a picture is selected, the side panel has a tab **Picture styles**, opened by itself when a picture becomes selected. At its top a button as wide as the panel opens Trace image; under it, laid out as the gallery, a small picture of every style (a triangle drawn in it), and a click on one opens Style trace with that style chosen.
* **The pictures of the styles are a third smaller, black lines on white** (baseCreator).
* **Photo editor** (baseCreator): **Arrange → Edit image…**, the menu of the right mouse button, or the orange button at the top of the **Picture styles** tab. A brush, an eraser, a clone stamp and a fill, in greys only, with size, hardness, opacity, tolerance, Undo and Redo (the undo keys work in it while it is open); the drawing changes only on Apply.
* **Convert to image…** (baseCreator): the selected shapes (no pictures among them) as one picture, with a preview, resolution, size, filled closed shapes and line width; **Delete the objects afterwards**, and **Hide the objects** for the preview only. The picture goes on a layer without other shapes.
* **Hide the picture** in the windows Trace image and Style trace (baseCreator): the result alone in the preview.
* baseCreator v2.7.0.

## v0.9.5

* **Geometric polygons** (Arrange → Geometric polygons…, and a new style of Style trace; baseCreator): the dark shape of the picture split into polygons (triangles and quadrangles), more of them where the picture has edges, with a gap between them and round the outline, as geometric (low poly) wall art. Settings: gap between the polygons, number of polygons, follow the edges; another seed gives other polygons.
* **Style trace: the values of the settings are seen in every language** (baseCreator): a long name pushed the slider and its value out of the column; every setting now has its name on a line of its own and the slider under it.
* baseCreator v2.5.1.

## v0.9.4

* **Style trace: V-carve** (baseCreator): lines at an angle of your choice, the width of the lines apart, each cut into pieces whose brightness sets how wide the line is there: thin in the lights, wide in the shadows, as a V-bit cuts deeper and so wider. Each line is one closed outline, smooth or angular. Settings: width of the lines, length of the pieces, thinnest line, angle.
* **Trace image: no long straight lines across the preview** (baseCreator): sharp turns of an outline were drawn as long spikes; the preview and the shapes on the work area are drawn without them (and faster with thousands of outlines).
* baseCreator v2.4.0.

## v0.9.3

* **Adjust image shows its result on the work area at once** (baseCreator): the work area kept the picture as it was before Apply (and before undo), while the project and the G-code had the new pixels.
* **Every Apply button is green** (baseCreator).
* baseCreator v2.3.1.
* **The preview has the colour under the work area** (of the theme, or the one chosen in the view options) instead of black: the tab round the options, and round the sheet.
* **Auto-save in the program options** (from baseCreator, the same in every program): on or off, and how often (10 s to an hour, 2 minutes to begin with).

## v0.9.2

* **Faster drawing of the toolpaths** (the preview and the Toolpaths button): moves that follow each other are one line, straight runs one piece, points closer than half a pixel and what is out of sight are left out.
* **The toolpaths over the work area are not made again while a shape is being dragged**: the old ones stay until the drag ends.
* baseCreator v2.2.0.
* **Import of EPS and VectorCraft drawings** (File → Import → Import Adobe Illustrator / PDF / EPS / VectorCraft…, File → Open…, or a file dropped on the window): a `.vectorcraft` file (VectorCraft 0.8 and later) with its paths, colours, layers and pictures; an EPS (also with a TIFF preview): the one VectorCraft writes with its pictures, others as PostScript (their paths).

## v0.9.1

* **View menu: Preview and Preview G-code**, as the buttons of the main window (as in MillCreator).
* **A drag with the right mouse button moves the view of the editor**, on the work area and beside it (before only the middle button did, or the Pan tool); a right click that does not move still opens the menu.
* baseCreator v2.0.1.
* Updated dependencies (zip 9.5.0).

## v0.9.0

* **Project setup** (File → Project setup…, and the window of every new project): a sheet of a paper size that fits the plotter, or a cylinder on the rotary attachment, with a picture and its sizes.
* **Two-sided drawings**: side A and side B, turned over round the axis chosen, with marks at the corners; the shapes of the other side show as **ghosts**, which can be clicked to align and snap to. The preview has a switch of the sides; **Save G-code** and **Preview G-code** ask how: one file with a stop to turn the sheet, one without, or a file for each side.
* **The start window of the project setup**: the green **Apply** and the blue **Skip** are bigger, in the middle at the bottom under a line; the pictures are bigger and in the middle. **Skip** or closing the window gives a project on one side over the whole work area of the plotter.
* **The switch of the sides** over the work area has the colour of the theme.

## v0.8.7

* **Web server and API** (Settings → Program options…, off by default): a page in the browser, also on a phone, with the plotter, the job, the camera and the project, and STOP / Home / jog buttons; an API for other programs at `http://localhost:8767`, behind an access phrase (at first `PenCreator`; no encryption). The same server as in LightCreator (8765), MillCreator (8766) and BaseCreator (8768).
* **File dialogs:** rfd 0.18.

## v0.8.6

* **Time of a drawing** with the acceleration of the plotter, its corners and look-ahead.
* **No-go zones** (clips, a ruler): moves with the pen up go round them, a line through one is a warning. **Add as no-go zone** (right-click, Arrange), a **No-go zones** tab, **Machine → No-go zones…**, **View → Show no-go zones**.
* **Rotary attachment** (device settings → Rotary): drawing round a cup or a bottle; lines of the way round on the work area and a warning when the drawing is higher.
* **Nesting** by the real outlines and onto new sheets in tabs of their own.
* **Properties → Layer** as in LightCreator; closing the last drawing asks whether to close the program.
* **Menus:** Plotter → Layer presets…, Preview G-code; more in the right-click menu.
* **Help:** the quick guide (F1) has the new tools; `TESTS_ON_DEVICES.md` lists the machines the program is confirmed on.

## v0.8.5

* **Recording tab:** a new tab of the side panel with a panel for each camera of the device, named after the camera: **Take a photo**, **Record video**, the **Time-lapse**, the **Video format**, the **Folder** and the way its **Camera view** opens. Each camera records on its own, with its own settings kept with it; a camera that records and is not shown reads its own picture. With more than one camera the names of the files have the camera in them. The camera view keeps only the buttons: a photo, a video, the time-lapse started and stopped.
* **Time-lapse photos with the pen moved aside** (on the Recording tab): during a job a picture that is due waits for the next move with the pen up; the head goes to a place you set (machine coordinates, **Use the current position**), waits a moment, takes a new picture, comes back and the job goes on.
* **After every lift:** a new way of the time-lapse, a picture every time the pen goes up, with the head moved aside. The drawing takes much longer.
* **HPGL:** the HPGL page of the device settings has **Way aside for photos**, the plotter's own commands for the trip (for example `PA0,8000;`).
* **Split long lines** (on the Recording tab): long straight lines are sent as 2 to 256 shorter ones, each at least a set length, so a job can stop sooner and its progress moves more evenly. The path stays the same.
* **Help:** the wiki describes the Recording tab, the photos aside and the split lines.

## v0.8.4

* **Style trace:** **Arrange → Style trace…** (also in the right-click menu of a picture and in **Properties**) draws a picture again as lines in one of 19 styles: squiggle, sawtooth, springs, spiral, waves, halftone circles, etching, squares, needles, Truchet tiles, contour lines, Hilbert curve, stippling, one continuous line (TSP), triangles and cells, line art, flow lines, sketch and scribble. A live preview, the settings of each style, tone (black and white point, gamma), a random pattern for the random styles, and the layer the lines go on. The lines go on the first empty layer that draws outlines; every dot of stippling is drawn. A layer that already holds shapes keeps how it works.
* **Help:** a new wiki page **Style Trace** (**Obrysuj w stylu**).

## v0.8.3

* **Drag knife:** a plotter can cut (vinyl, paper, card, stencils) in place of drawing: on the **Pen** page of the device tick **The tool is a drag knife**. The offset of the tip is made good at every corner (the blade turns round a sharp corner on the spot), the holes are cut before the parts round them and a closed outline is cut on past its start, so it closes; **The cutter makes good the offset itself** for vinyl cutters that do it in their controller. The preview shows the path of the axis and what the tip cuts.
* **Knife library:** **Plotter → Knife library…** has ready-made knives (the 30°, 45° and 60° blades and a drag knife in a holder of a CNC machine) and your own: **Copy** makes one with a name, the offset of the tip, the corners, the overcut and notes. A device picks its knife from a list; the library is kept with the settings and in the backup.
* **HPGL commands of a device:** a device with an HPGL plotter or cutter has an **HPGL** page, only such devices have it: what is sent at the start and at the end, pen or knife down and up, the speed (with a top limit, or never) and the force of the knife (or never). **Back to the usual commands** puts the defaults back.
* **Help:** a new wiki page **Drag Knife** (**Nóż wleczony**), and the README and the wiki list the machines PenCreator has been tested on (a pen plotter built after the Drawing Robot, Arduino UNO, CNC Shield, GRBL).

## v0.8.2

* **G-code in the units of the machine:** a device set to inches gets **G20** and every length and feed in inches; a device in millimetres **G21** and millimetres. Before, every program was written in millimetres whatever the device said: check the units of your devices before the first job.
* **Units of the program:** **Settings → Program options… → Units** shows lengths in millimetres, centimetres, metres, inches or feet, or as the device. They are used by the sizes in **Properties**, the ruler, the **Dimensions** and the preview. The device window offers millimetres or inches, the units of the controller.
* **Both units** when the program and the machine count in different systems: the dimensions and the ruler show **25.4 mm [1.000"]**.
* **Texts and help:** other programs are named only where their files are read or written.

## v0.8.1

* **Dimensions:** a button next to **Toolpaths** shows the drawing as on a technical drawing: the width and height of the whole and of every outline (the outside and the holes), and the diameters of the round ones, the same ones named once (**4 × Ø 6**). The preview has a **Dimensions** button too.
* **Ruler (M):** a new tool. Drag or click two points for the length, ΔX, ΔY and the angle. It snaps to nodes, to the middles of segments and to the centres of circles and ellipses. A click on a straight segment gives its length; on a circle its radius and diameter; on an ellipse both radii; on a curve its length, and for an arc of a circle the radius drawn from its centre.
* **Right click with a tool** is a double Escape: back to selecting. In node edit a right click on a node or a segment opens the menu of the node bar.
* **Node bar:** the keys are in the names (**Break (B)**); **Smooth** has the key **G**; the radius stands after **Round (R)**; **Open / close** is gone (Break opens, dropping an end on the other closes).
* **Shift** draws a circle with the ellipse tool and a square with the rectangle, also while the shape is being drawn.
* **Several objects selected:** each one has a thin dashed frame of its own.
* **Objects of a layer that is not made** are faded clearly towards the work area.
* **The preview:** its options are buttons, light blue while they are on.
* **A drag that went on after the button was let go** (an object, a slider or a colour following the pointer) is ended.
* **TIFF pictures** (`.tif`, `.tiff`) are read like the other pictures.
* **Device window:** **Connection** is the second page, after **General**.

## v0.8.0

* **Files of LightBurn and MillMage, both ways:** checked against the same drawings saved by LightBurn 2.2 and MillMage 0.9.
  * **Import:** MillMage projects (`.mage`, **File → Import → Import LightBurn / MillMage project…**, the file window and drag and drop), the Illustrator files of the old PostScript kind that LightBurn writes, and the pictures inside an SVG (on the active layer). DXF of both kinds (current and R12, *legacy*) and LightBurn projects were read already.
  * **Export:** **File → Export → Export DXF…** (the current kind, as LightBurn writes it), **Export DXF R12 (legacy)…**, **Export Adobe Illustrator…**, **Export LightBurn project…** (`.lbrn2`, or `.lbrn` when you name the file so) and **Export MillMage project…**. **Export SVG…** keeps the pictures now. Pictures go into SVG, LightBurn and MillMage files; DXF and Illustrator have no room for them.
  * A LightBurn path closed by a curve into its first point came in slightly flattened there; fixed.
* **Auto levels** in the image import window changed nothing on a real photo (it has a black and a white pixel somewhere). Now the outer 0.5 % of the pixels on each side are left out, and while it is on the two sliders of **Levels** are locked and show the range found in the picture.
* **LinuxCNC (file):** a controller for machines run by LinuxCNC: no connection, **Start** saves the G-code file.
* **Pen lifted by G-code of your own:** separate lines for up and down (for example `M3 S1000` / `M5` for a solenoid, `M280 P0 S…` for a servo on Marlin). Plotters with a language of their own (AxiDraw / EggBot, HPGL) do not offer it. Not tried on a real machine yet: try the first job with no paper.
* **Preview:** **Paper colour** in the bar of the preview (white until you choose one).

## v0.7.0

* **AxiDraw / EggBot and HPGL plotters:** the Connection page offers them after the GRBL versions. The program's G-code is turned into the plotter's own commands, so Start, the progress, the stop at a pen change, Pause and Stop work. Not tried on real plotters yet: try the first job with the pen raised and no paper.
* **Adding a device:** one window with the basic settings, as in LightCreator: the controller (the GRBL versions or a plotter), the connection with **Read from device**, the work area, the machine zero and how the pen is lifted, an optional camera, **Worth checking**, and **More settings…** for the whole device window.
* **Camera view as in LightCreator:** a separate window, a tab of the side panel or a tab of the work area, chosen in the view and kept for each camera; the picture zooms with the wheel or the zoom bar, moves and fits; the window keeps its place.
* **Paste a picture:** Ctrl/Cmd+V or **Edit → Paste** with a picture in the clipboard (a screenshot, a picture copied in a browser) opens the image import window with it. Shapes copied in the program are still pasted as shapes, unless a picture was copied after them. On Windows and Linux Ctrl+V over the drawing pastes the copied shapes again.
* **Image import window:** it keeps its size (in Polish it grew to the width of the screen), and the picture zooms and moves as in the trace window.
* **One zoom bar for every picture:** zoom in, zoom out and the whole picture, with the zoom, in the lower left corner of the preview, the trace and import windows, the G-code viewer and the camera view; in the preview it also fits all the objects (the fit icons left its title line).
* **Node editing:** keys D delete, I insert a node, L line, S curve, C corner, R round, B break the path at the node (also a new **Break** button); a node dropped onto another one joins them (the ends of a path close it, neighbours merge, the ends of two paths make one).
* **Properties:** arrows of their direction before W and H. **Font list:** the arrows go through the open list and change the font; ten fonts are seen.
* **Secondary grid:** drawn only at a zoom of more than 200 %.
* **Windows of their own** (a tab taken out, the camera) have the bar of the main window and square corners.
* **grblHAL and FluidNC:** the start-up line of grblHAL is known (no wait after connecting), its build info is read whole, and the Control tab shows **Not homed** and the tool in the spindle.

## v0.6.2

* **Copy and paste with other programs:** a text field takes what you paste from another program, and **Copy** on a message reaches other programs. The builds had no access to the clipboard of the system, so this worked only inside the program.
* **The address of a camera:** new lines and spaces around a pasted address are cut, and the settings of a device cannot be saved while a camera has no address.

## v0.6.1

* **USB keyboards and pads:** **Machine → Control devices** connects a keyboard and any number of pads, each with its own keys for the moves, Stop, Pause, Home and the pen up and down. A machine can have its own device; otherwise it uses the default one. The devices are common to LightCreator, MillCreator and PenCreator and are kept in the backup. Only the window in front takes the presses, and a move lasts while the key is held.
* **New colour schemes:** Superman, Batman, and Joker in a dark and a light version.
* No more compiler warnings when building.
* **Cameras:** the camera of the computer now works in the released programs (it was left out of the builds, so it said this version cannot use it); macOS asks for the permission.
* **The page of the cameras** is the same as in LightCreator: the test of a camera, the picture settings and the lens correction are new.
* **Messages can be copied:** select the text of a message or the status line with the mouse, or use **Copy** on the right button.
* **macOS:** when the system blocks a controller or a camera on the local network, the message says where to allow the program (*Privacy & Security → Local Network*).
* **Edit → Copy and Paste** of the menu work in a text field; they copied and pasted shapes of the drawing.

## v0.6.0

* **One quick guide:** the sections on the window, drawing, import, the gallery, the machine and the keys are the same in every program (F1). It now also covers editing nodes, rounding corners, locking and the gallery.
* **Backup:** the zip now holds your layer presets. Restoring puts them in place of the current list; an older backup without them leaves the list alone.
* **Start** is the word *Start* in every language.
* Closing the window of the picture under the drawing turns its corner handles off.
* In Polish, *Export* in the File menu is *Eksportuj* and *Opacity* is *Przezroczystość (krycie)*, as in the other programs.

## v0.5.9

* **Negative image** is now also in Properties of a selected picture.
* **Fix:** a job started right after **Check the program** with *Check the program before every run* switched on could stay at 0 lines: leaving check mode restarts GRBL, and the first lines were lost. Nothing moved.
* **Fix:** **F1** did not open the quick guide. It does now.
* **Fix:** some symbols showed as empty boxes: the buttons in the layer presets window, the delete button of saved positions and of the rows of a CSV file, and the mark in front of the explanation of an alarm or error in the console.

## v0.5.8

* **File → Print…** (Ctrl+P): the design on a paper printer, or as a PDF.
* **Help → Quick guide** (F1), in English and Polish.
* **Camera overlay** in the View menu, in place of the background picture: a photo or the live camera under the drawing, aligned by its corners or by reference points kept with the device, and saved with the project.
* **Machine menu** the same as in the other programs: **Switch device…**, **Frame**, **Start job** and, on Linux, **Share over network (ser2net)…** are new in it. **Export diagnostics (zip)…** is also in the Help menu.
* **Fix:** a stop during a check of the program left the next job not moving: the controller was put back into check mode.
* The keys and tools that worked only in LightCreator now work here: Space for the hand, the arrows to move the selection, polygon sides and spiral turns, the boolean buttons on the palette.

## v0.5.7

* **The text tool works:** a click with **Text (T)** did nothing here. It puts a text on the work area and the Properties tab opens with the field to type in, the font, size, style, spacing and alignment, and **Convert to curves** (baseCreator v1.63.0).
* **Console:** the **Up** and **Down** keys in its field go through the commands you sent from it, and only those. Your commands have a colour of their own. **Settings → View options…** has the font size and the colours of the console (baseCreator v1.62.0).

## v0.5.6

- **The same file formats in every program.** *File → Import* now also has *Import SVG…* (`Ctrl+I`) and *Import Adobe Illustrator / PDF…*: the paths are added to the open drawing, on the layer of their colour or of the Illustrator layer, and one undo takes them back. *File → Export* now also has *Export SVG…* and *Export PLT / DXF…*: the outlines of the whole drawing, not the moves of the machine. baseCreator v1.60.0.
- **Plugins:** a plugin that names a program this version does not know yet is no longer taken for a broken one (baseCreator v1.59.0).

## v0.5.5

* The menu titles **Machine** and **Plotter** have icons like the other titles (baseCreator v1.57.0).
* **Safety: only ASCII goes to the machine** (baseCreator v1.58.0). GRBL takes every byte above 127 for a command of its own, even inside a comment: a Polish letter in a layer, bit or pen name or in the notes (ń ends in 0x84, the safety door) could stop the job or change the speed. The letters lose their marks (ń → n) in the comments and in what is sent; a line longer than the buffer of GRBL no longer hangs a job.
* **More comments in the G-code:** where every layer, the fill and every line starts and ends, every depth/pass, the elements of *One element at a time*, the settings of every layer, the job and its end; at most 70 characters each. *Remove comments* leaves them out.
* **About:** the list *Made with* fills the window, however tall it is made (baseCreator v1.58.1).
* **Festive icons and colour schemes** end on the last day of the holiday: Halloween on 31 October, Christmas on 26 December, the New Year on 1 January, Easter on its Monday.
* **Wiki:** a new page **Panes and Tabs**: how to work with panes, tabs and windows of their own, and with the right panel.

## v0.5.4

* **macOS:** the keys of the menus that the system menu bar does not own (Cmd+E, Cmd+Shift+P, Cmd+L, Cmd+=, Cmd+-, Cmd+Shift+0/9…) work now; they did nothing there. The G-code text tab has the name of the project in its first line, as the saved file does (it had `name.nc`).
* **The same menus in all three programs** (baseCreator v1.56.0): File · Edit · Insert · Arrange · View · Machine · Plotter · Settings · Help, with the standard entries in the same order. *Pen library…* moved from *Settings* to *Plotter*. The keys shown in the menus now work in the menu bar of the window too (Windows, Linux): Ctrl+L, Ctrl+Shift+L, Ctrl+=, Ctrl+-, Ctrl+Shift+0, Ctrl+Shift+9 did nothing there before.
* **Ctrl+E exports the G-code**; Ctrl+Shift+G is only *Ungroup* again (it was the key of both, and on macOS the menu could take it for the export).
* **The G-code buttons** (*Preview G-code*, then *Save G-code*) stand in the bar beside the buttons that show things (*Toolpaths*, *Preview…*), not at the far right.
* **Video format** (camera view): *Automatic* copies the stream of an IP camera into an MP4 file as it comes (no decoding, no encoding, no load on the processor); *MP4*, *AVI* (Motion-JPEG) to choose. **Camera options** under the address of a stream: *Use UDP for RTSP*, *Low latency* (off by default). baseCreator v1.55.0.
* **G-code text tab follows the project:** while it is open, saving the file, a new note, a change of a G-code setting or of a postprocessor makes the text again (never when it has edits by hand). *Make again* is green. A window of a tab (preview, G-code text, camera) no longer shakes. baseCreator v1.53.1.
* **More camera streams:** `udp://` and `rtp://` (MPEG-TS or RTP, also multicast) and `rtmp://` addresses are read by the ffmpeg of the program like RTSP; a stream that gives nothing for 20 seconds is opened again. baseCreator v1.53.0.

## v0.5.3

* **Preview opens in a pane** (never also in a window of its own); a window of a tab (preview, G-code text, camera) stays where it was put instead of sliding down.
* **Camera files:** pictures and videos go to the folder `camera` next to the project file (`camera00`, `camera01`… when it is there already), and their names start with the project file name.
* **Notes of the project** (the Description tab) are written at the start of the G-code as comments.
* **Panes made of tabs:** every pane has a bar of tabs (no list to choose from); tabs are dragged between panes or moved from the right-click menu; the last tab closed closes the pane; nothing is opened twice (a project that is open is shown by its tab). **Preview G-code** is a tab with the G-code as coloured text that can be edited (it asks to save the edits when closed). The preview has a zoom slider; the preview, the G-code text and the camera can go to a window of their own. The About window has the home page and a list of the credits. baseCreator v1.51.0.
* **Layer presets** (the pen settings of a layer, saved under a name) in the shared window of baseCreator: search, rename, delete, export and import of a file. baseCreator v1.50.0.
* **Show variable names** (*View options*, off by default): the name of the variable beside the label of a field that has one (device, layer); a click copies `{name}`. baseCreator v1.49.0.
* **G-code of the file:** a new device page *G-code* with *Very start of the file*, *Very end of the file* and **Own file format** for controllers (decimal point after whole numbers, `%` lines, the dwell word, line numbers, no comments), and `{variables}` in the G-code of the pen change; all off by default, the file is the same as before. baseCreator v1.48.0.
* **Layer names** beside the colours (*View options*, off by default), **Preview G-code** next to *Save G-code* (shows the program without saving it) and *Preview G-code after saving* (off by default). baseCreator v1.47.0.
* **Split view:** the work area in up to three panes (the active drawing, another open drawing to look at, the preview, the G-code analysis, the camera), side by side or stacked, with *Show beside* in the tab menu, and a pane can go to a window of its own on another monitor. The layout is remembered. baseCreator v1.46.0.
* **About window:** thanks to Jakub (CNC KpK) for the ideas and suggestions for improvements, with a link to the channel. baseCreator v1.45.0.
* **Insert menu:** also has *Online clipart…*.

## v0.5.2

* **Insert menu:** the tools of the left palette that insert objects (and the generators of plugins) as menu commands.
* **Plugins:** the check for newer plugins at the start is on by default, and a window lists the plugins that are out of date (**Update all**, **Plugins**, **Later**).
* **Camera:** **RTSP** streams (decoded by ffmpeg, which the packages bring), **Take a photo**, **Record video** (Motion-JPEG AVI) and a **time-lapse** every N seconds or after each layer of the job, all into a folder you choose; a recording goes on while the camera view is closed. baseCreator v1.41.0.

## v0.5.1

* **Colours:** the background and the work-area colours of the view options work (they did nothing here) and are saved, also in a backup.
* **Preview:** the fit buttons are next to *Reset view*; the title bar has only the pin button.
* **Background picture:** *View → Background picture…* puts a photo, a plan or a scan under the drawing, with four corners to drag and an opacity.
* **Plugins:** any number of postprocessors can be on at once (they run in the order they were ticked); the new plugin **Barcodes** makes Code 39, Code 128 and EAN-13.
* **Trace image:** zoom in, zoom out and reset-view buttons; the *Trace* button is green. baseCreator v1.40.0.

## v0.5.0

* **DXF import:** File → Import → Import DXF… (also Open and drag and drop): lines, polylines with bulges, arcs, circles, ellipses, splines and blocks, in millimetres by the unit of the file, with the layers of the DXF on the free layers of the project; lines that meet become paths. **Auto-join paths…**, **Close path with tolerance…** and **Export selection as SVG / DXF…**.
* **Shape commands and design tools:** **Dogbone / T-bone corners…**, **Export selection as SVG / DXF…**, and in the Arrange menu a **circular array**, **copy along a path**, **text on a path**, **trim by shape**, **remove duplicates**, **break apart**, **simplify**, **serial text**, **barcode / QR code**, **nesting** and a **Measure…** window.
* **Control tab:** **overrides** of the feed (GRBL 1.1 and newer) and **saved positions** to jog back to (X and Y only: there is no Z axis).
* **Device settings:** **Smoothieware** is a firmware choice of the Connection page.
* Updated dependencies. baseCreator v1.39.2.

## v0.4.2

* **Preview as a tab:** the preview window has a button in its title line that pins it as a tab of the work area, next to the drawings and the camera view, and a button in the tab that makes it a window again.
* **Plugins:** every plugin that has something to set (a G-code postprocessor, for example *G-code tools*) has a tab of its own in the right-hand panel; the postprocessor is no longer chosen in the Plugins window. The official plugins are translated into Polish, German, Italian, Finnish, Chinese and Hindi.
* **Import / Adjust image:** the dialog follows the size of the window, with the buttons at the bottom, and a new **Levels** column: a histogram of the greys with two sliders for the range.
* **Trace image:** the dialog follows the size of the window; the preview zooms with the scroll wheel, moves by dragging and shows the whole picture again on a double click.
* **Tool palette:** when the window is too low for it (Full HD with the taskbar showing), the buttons grow smaller instead of the palette scrolling.
* Updated dependencies. baseCreator v1.34.1.

## v0.4.1

* **Pen change at a fixed place:** the device settings, page *Pen*, have a place for the pen change (X and Y in the coordinates of the work area, it may lie outside of it), optional G-code to send there (up to 20 lines, for a mechanism that changes the pen by itself) and a switch for the stop (`M0`). When the next layer needs another pen, the pen goes up, the plotter drives to that place, runs the lines and stops so that the pen can be changed by hand or by the mechanism; the way there is part of the preview and the estimate. Without a place the job stops where it is, as before. Tried in the simulator only.
* **Draw one element at a time, or only the selection:** two options in the Control tab, under Frame / From line… (this session only, not saved; they can be used together). **One element at a time** draws each element, a group (even over several layers) or a shape that is in no group, completely, with all its layers and all their passes, before the next one, the nearest element first; it is meant for layers that use the same pen (with different pens the pen is still changed at every switch). **Selection only** draws just the shapes that are selected on the work area when the G-code is saved or the job is started. Both change the G-code, the preview and the estimate, and Frame follows the selection.
* **Machine menu:** *Device settings…* opens the settings of the device, like the button of the Device tab.
* **Camera view:** a tab of the work area next to the drawings (there is no floating window); the picture is fitted to the window up as well as down, in steps of 0.01 so that it does not tremble. A stream that is not drawn is stopped.
* **Windows:** the pop-up windows are moved only by their title line (the pointer is a hand there, a normal one over the icons) and no longer stick to the pointer after a click. The buttons of the device window and of the other dialogs stand at the foot of the window under a line, and the lists of the pen library and the other windows fill their window.
* **Jogging:** jog, jog cancel, Home, Unlock, Pause and Resume follow the GRBL version of the Connection page; hold to move is only for GRBL 1.1 and newer.
* The tests run the generated jobs against the real GRBL firmware (a simulator) in CI.
* baseCreator v1.30.0.

## v0.4.0

* **Raise the pen / Lower the pen** on the Control tab: the pen goes up or down where it stands, with the Z axis or the servo of the device.
* **GRBL versions:** the Connection page of the device has a *GRBL version* choice: 1.1 or newer (the default), 1.0, 0.9, 0.8 or 0.7 or older. The older boards report the position in their own format and have no `$J=` jog (the program jogs with ordinary moves); GRBL 0.7 has no real-time commands (no status, Pause, Home or Unlock) and cuts lines longer than 49 characters. A servo pen lift (`M3 S…`) works with every version.
* The firmware settings table, the quick guide and the clipart window no longer grow to the height of the screen.
* baseCreator v1.24.0.

## v0.3.9

* Small refinements to the look of the program.
* baseCreator v1.22.0.

## v0.3.8

* **Tabs of open drawings:** *New* opens a new tab (at most 10) instead of replacing the drawing; each tab has its own undo, view and file, a dot marks unsaved work, **Ctrl+1…9** (0 = the last) switch tabs and **Ctrl+W** closes one. Closing the program goes through the tabs one by one and asks about each unsaved one; every tab has its own recovery file; closing the last tab closes the program.
* **Control tab:** Home, Unlock, Pause and Resume in a block of 2 × 2 with coloured icons (also in the Device tab), START and a **STOP** that is live only while the plotter works, **Frame** and **From line…** with icons, the Zero buttons in a grid of 2 × 2, Move above the jog buttons and Speed under them.
* The bar over the work area keeps the editing controls, Toolpaths, Preview…, Camera view, the size of the selection and **Save G-code**.
* The ring round the active layer colour is no longer cut off; the Generate shape… and Import windows of plugins keep their height instead of growing to the height of the program window.
* `Fit work area` / `Fit all` moved to **Ctrl+Shift+0** / **Ctrl+Shift+9** (Ctrl+0…9 switch tabs).
* baseCreator v1.20.1.

## v0.3.7

* **G-code viewer:** *File → View G-code file…*, a dropped `.nc` / `.gcode` / `.tap` file, or the **View G-code file…** button on the start screen (no project is started; closing the viewer returns to the start screen) shows the toolpath: flat, or in 3D when Z changes, with zoom, pan, rotation, **Reset view**, hidden rapid moves, colour by height, size, cutting length and a time estimate.
* **Navigation cube** (like in FreeCAD) in the 3D views, i.e. in the G-code viewer and in the 3D view of a plugin's import window: click a face, an edge or a corner to look from there, the arrows turn the view by 15°, drag the cube to rotate.
* The edge of the side panel no longer lights up and takes the drag while the pointer is over a window; the list in the Plugins window is not taller than its window.
* `examples/`: a badge with four pens as a project (`.cre`) and its G-code.
* baseCreator v1.17.0.

## v0.3.6

* **Pens as tools:** a library of ready-made and own pens (width and height of the mark, tip turn, ink colour, opacity, ends), a pen choice on the layer, and the preview draws the lines the way the pen makes them.
* **Pictures are drawn:** the *Picture* drawing of a layer (dithered rows, dots, hatching by tone) with the dithering methods of baseCreator; a picture put on a layer switches it.
* **Preview:** *Fit to the work area* and *Fit to the elements*, as icons in the title line (like in LightCreator).
* **Plugins:** the import window has a form, a preview and a 3D view (for example the STL projection plugin); the generator window has a preview and pictures (for example the box nets to cut out of card); PDF / Illustrator import can use the layers of the file. Plugins can import a KiCad board, Gerber, EAGLE and EasyEDA boards (to plot the traces) from the official list.
* The Device tab uses the shared XY jog pad; the About window shows the baseCreator version.
* egui / eframe 0.37; baseCreator v1.15.0.

## v0.3.5

* **Properties tab:** when one picture is selected, an *Image* section has the buttons **Adjust image…** and **Trace image…** (shared by all programs), so tracing a picture into outlines does not have to be looked for in the menu.
* baseCreator v1.5.0.

## v0.3.4

* **Same shape tools everywhere:** the operations on shapes that LightCreator had (union, intersection, subtract, exclusive or, offset shape, round corners, convert to curves) are now in the shared editor of baseCreator and in the Arrange menu and the right-click menu of every program (Shape operations submenu).
* baseCreator v1.4.0.

## v0.3.3

* **Links open again:** the download page from the update window, Help → Project page on GitHub and the list of plugins did nothing, because the program was built without the link-opening feature of its GUI library. A test keeps it.
* **Right-click menu** on a shape (copy, paste, duplicate, delete, group, lock, flip, turn, arrange, adjust and trace a picture), shared with the other programs.
* Documentation: design tools, pictures, the side panel and the layer bar.
* baseCreator v1.3.0.

## v0.3.2

* **Pictures:** File → Import → Import image… (or drop a PNG, JPG, BMP, GIF or WebP file) with the same import dialog as LightCreator; Arrange → Adjust image… and **Trace image…** turn a picture into outlines to plot.
* **Side panel:** the tabs can be dragged into another order (remembered, also in backups), and a button collapses the panel to a narrow strip with the tab names written vertically; a click on a name opens the panel on that tab.
* **Layer bar:** more room between the colours and at both ends, so the outline of the first one is not pressed against the arrow.
* baseCreator v1.2.0.

## v0.3.1

* **Control tab redesigned:** big position readout with X0/Y0/Z0 next to it, Zero all / Zero X and Y, Go to X0 Y0 / Z to safe height, a separate Move section (XY and Z lines, a text field for any step), speeds in their own section (loaded from the device each time), bigger centred jog buttons and a slimmer Probe section.
* **One move per click:** a jog click used to be sent again on every frame while the mouse button was down; now it moves once (unless Hold to move is on).
* **Alert window:** when the machine alarms, stops or stops answering during a job, a big window explains what happened, with red **STOP** and orange **UNLOCK** buttons.
* **Layer bar:** the selected layer's outline is no longer clipped, and the bar ends exactly at the work panel.
* **Layer order:** layers can be moved earlier/later in the job (chevrons in the Layers panel); the plot follows that order.
* **Update check:** Help → Check for updates, and an option to look for a newer version at start (Settings → Program options).
* Windows (preview, …) keep their size; double Esc selects the Select tool.

## v0.3.0

* **Layer bar** under the editor, the same in all programs: one row of **64 layer colours** (arrows or the wheel scroll it; a dot marks layers with shapes). A click puts the selected shapes on that layer (or, with nothing selected, makes it the layer to draw on); a double click opens its options. One palette in all programs. Projects with fewer layers open with the rest added.
* **Autosave and recovery:** a project with a file is saved to it while you work; one without a name goes to a recovery file, offered as a big **Recover** button on the start screen, and removed at the first save.
* **Ctrl / Cmd** click and drag add to the selection, like Shift.
* Two new buttons at the bottom of the tool strip: **Generate shape** (plugins) and **Online clipart**.
* **Plugins:** an official list (Settings → Plugins… → Official plugins) with Install / Update; the Plugins window no longer grows to the height of the screen.
* **Security:** plugin zips are installed from exactly the bytes that were checked, with real size limits; backups are restored with limits; temporary files (print, ser2net) are private; rustls 0.23.46 (four advisories); build actions pinned.
* macOS releases are only the `.dmg` (no more `.tar.gz`).
* baseCreator v1.0.0.

## v0.2.9

* **Official plugin list** (Settings → Plugins… → Official plugins): all plugins of the repository *baseCreator-plugins* (also those for other programs) with **Install** and **Update**, checksum check, and a switch to look for updates at the start (off by default). A fractals plugin (Sierpinski, Koch, Hilbert, dragon curve, Pythagoras tree) and more are in the list. Guide for authors and the way to send a plugin: the plugins repository.
* baseCreator v0.9.9.

## v0.2.8

* **Plugins** (Settings → Plugins…): packs without code (clipart, presets, translations, data files), importers of other file formats, generators of shapes with a form and G-code postprocessors; scripts (Rhai) run in a sandbox, the output of a postprocessor is checked and controller commands are refused. File → Import → *Import with a plugin…* and *Generate shape…*. Shared with the other programs on baseCreator; see the Plugins wiki page.
* Plugins can bring machine presets of class `pen`.
* baseCreator v0.9.8.

## v0.2.7

* **Import of UGS Designer files** (`.ugsd`, File → Import → Import UGS design…, also drag and drop): shapes, rounded rectangles, ellipses, text and pictures; every way of cutting of the file (cut type, depth, feed, spindle speed) becomes a layer (pockets and fills are filled, the rest is outlined). Hidden objects are drawn too.
* **Imports (LightBurn and UGS) are really imports now:** the shapes are added to the open drawing, selected and can be undone with one step; the layers of the file are used only for layers that have no shapes yet. They no longer replace the project or appear in the recent files.
* baseCreator v0.9.7.

## v0.2.6

* **Machine control:** the **Control** tab (work and machine position, zero and G54 … G59, jogging by steps or by holding a button, keyboard jogging, macros with variables, G-code before and after every job) and the **Machine** menu (settings of the controller `$$` with search, backup before the first change, restore, factory reset; calibration; diagnostics with statistics, maintenance reminders and a zip; **Start from line…**; **Check the program**). A job stops at a change of the pen.
* **Copies of the settings of the controller** are kept with the device (made at the first connection and whenever the settings differ from the newest copy, with a message saying what changed); they are part of the backup of the program.
* Alarms and errors of GRBL are explained in the console and the status bar, in 30 languages. A device can be read from the controller and started from a usual sheet size.
* baseCreator v0.9.6.

## v0.2.5

* The Dummy device: choose **Landscape** or **Portrait** for its A4 sheet, under the device list on the start screen and on the Device tab (new texts in 30 languages).
* No more moving of settings from the old per-program folders (v0.2.4 did it once); the shared folder is simply used. baseCreator v0.9.5.

## v0.2.4

* One data folder for all programs: `baseCreator` (macOS `~/Library/Application Support/baseCreator`). The clipart gallery is now **shared** by LightCreator, MillCreator and PenCreator; settings, device profiles, materials and tools stay separate per program in `apps/<program>/app.ron`.
* The first start after the update moves the old settings and pictures into the shared folder (the old folder is left untouched, identical pictures are not duplicated). `BASECREATOR_DIR` selects another folder.
* The gallery index is written safely and re-read, so two programs open at once do not lose each other's pictures.
* **Help → Download backup…** and **Restore from backup…**: one zip with the settings of PenCreator and the shared gallery. Restoring replaces the settings and adds the pictures to the gallery (nothing is lost or doubled); a backup made by another program is refused. The same entries as in LightCreator, made in baseCreator.
* baseCreator v0.9.4.

## v0.2.3

* A **Console** tab, as in LightCreator: the traffic with the controller, status polls on request, auto-scroll, clear and a line to send a command. It replaces the small console of the Device tab.
* baseCreator v0.9.2.

## v0.2.2

* The control bar has **Toolpaths**, **Preview…**, **Camera view**, **Frame**, **Start** / **Stop** and **Save G-code**, as in MillCreator; the device has a Connection page (serial port or network socket) and the Device tab connects to a GRBL plotter, homes, pauses and shows a console.
* **The animation of the preview works** (its buttons were inert).
* The preview window no longer has an *Export G-code…* button.
* baseCreator v0.9.1.

## v0.2.1

* The preview window is the same as MillCreator's and has an **animation**: back to the start, play / pause, speed (×0.25 to ×25) and repeat, with the time and the length.
* The pointer is the tool's only over the work area; the line of the side panel and the line between the list of layers and their options light up red and thicken under the pointer, and the latter is dragged to resize the list.
* baseCreator v0.9.0.

## v0.2.0

* Devices with the start screen of MillCreator (list, add, edit, duplicate, export, import, **I have no device**; **New** and **Open…** without a device use the Dummy), cameras with a Camera tab.
* 16 pen layers (colour, width, speed, outline / fill with lines / both, crossed lines, draw several times), the `pen` project section.
* The plot window and G-code for GRBL (Z axis or servo, `M0` between pens).
* PenCreator's own texts in 30 languages.
* The device section of the start screen is centred: *Add device…*, *Edit…*, *Duplicate*, *Import…* and, in a second row, *I have no device*; *Export…* and *Delete* are in the window of *Edit…*. baseCreator v0.8.1.

## v0.1.0

* First release: an early skeleton. The window, menus and editor of baseCreator, the clipart gallery, SVG / PDF / Illustrator and LightBurn import, the shared `.cre` project file with the Description tab; no plotting yet.
