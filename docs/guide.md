# User guide

[Setup](../README.md#set-up-once) / [Keyboard controls](#keyboard-controls) / [Project guide](README.md)

Open **Bluecrafting** on your Mac. For browser development, start `./run.sh` and open [http://127.0.0.1:4317](http://127.0.0.1:4317).

### Bring your previous builds to the Mac app

Stop the old server first. From the library, choose **File → Import Library…** (Shift-Command-I). If the library is empty you can also click **Import library…**. Select the old `data` folder, or the folder you chose for the old server. Select the folder that contains `library.sqlite`.

Bluecrafting copies new builds and compatible game caches. Your original folder stays unchanged. Importing again skips builds already in the Mac library, even if you have renamed or edited them. You can reopen a copied build without its original world.

If the window stops working during a copy, choose **Reopen**. Wait for your library to appear. If any builds are missing, import the same folder again to check for errors.

## Open a Java world

Click **Open a world**. Choose a folder or ZIP containing `level.dat` and the Overworld regions. Enclosing folders work. If several saves match, choose one. The map reads [stable Java releases from 1.21 through 26.4.1](specifications/world-import.md#supported-java-releases) in place. It never runs archive contents or changes your save.

- Shift-drag or right-drag to pan. Scroll to zoom at the cursor. Enter signed coordinates such as `-17, -65` in the X, Z field and press Return. Spawn takes you back. If the world spawn is in another dimension, **Origin** returns to X 0, Z 0 in the Overworld.
- Unexplored areas show the blue paper. Hatching and a warning indicate unreadable chunks. Point at one for its error. If it predates Java 1.21, select a different area or use Minecraft’s Optimize World on a copy of the save and open the copy. The lower left reports the surface height or missing terrain. Return to the library to open a different save.
- Drag a rectangle to select blocks, or click for one column. Both corner blocks and both heights count. The dimensions show width × depth × height. Select at most 64 million positions across 4,096 chunks.
- For a nonrectangular outline, click **Polygon** and choose at least three corners. **Undo point** removes the last one. Continue closes the shape. Blocks with centers on an edge count. Zoom in to see which cells are shaded. The crop keeps the surrounding rectangle for later additions.
- Check **Bottom** and **Top** before continuing. Bluecrafting estimates the ground, follows foundations down and includes the highest block or decoration anchor. For a buried room or a build on a steep slope, check the lowest floor. Type any height from -64 to 319. Redrawing updates only automatic heights. Delete a value to use the estimate again. **Clear footprint** resets both.
- **Detect terrain** looks for connected ground, plants and open water while keeping walls, floors and foundations. Leave a little space around the building so it can see the ground. Check where paths and slopes meet the walls. Uncheck **Detect terrain** or choose **Skip** to start with the full selection. Use **Terrain options** in the editor to run it again or clear its suggestions. You can orbit, pan and zoom during detection with the mouse or keyboard. Wait for detection to finish before picking a block. Cancel keeps the previous result. Manual changes survive either choice.

### Choose the game files

The map works without installed game files. It uses approximate material colors and shades the surface by height. The first 3D preview for each version asks for the matching client JAR by name. Click **Choose its file** and select that version from your installation.

If the file is missing, use [Minecraft Launcher’s version instructions](https://help.minecraft.net/hc/en-us/articles/360034754852-Changing-game-versions-). In **Java Edition**, open **Installations**, choose **New**, select the required version and click **Create**. Select the new installation in **Play**, launch it once and quit at the title screen without opening a world.

On macOS, press Command-Shift-G in the picker and enter `~/Library/Application Support/minecraft/versions/`. Open the matching folder and select the JAR, for example `1.21/1.21.jar`.

The app checks the version inside the archive and stores each version separately in the `cache` folder of your [library](#back-up-the-library). It never launches the JAR. You can reopen saved builds offline without the original world or JAR. If you remove a cache, the next preview for that version will ask for its JAR again.

### Inspect and measure

- **Continue** opens the 3D preview. Drag to orbit, Shift-drag to pan and scroll to zoom. When an editing tool is active, use right-drag to orbit. Click a block to inspect it. When zoomed in, drag to turn around the inspected block. Without a selection, start the drag on the block you want to keep in view. **Fit** beside **View options** resets the camera. **Back** restores the map and your outline.
- **Preview** opens the viewer on the same canvas. Switch between **Complete model** and **Layers**. Drag or click the slider, use the arrow keys when the slider has focus or step with **Previous** and **Next**. Layer 1 contains the lowest included block or decoration. Empty layers between floors still count. **View options** can dim or hide lower layers or simplify the original texture colors. **Back** returns to editing.
- **Inspect** shows the name beside the selected block. **Measure** takes two clicks. On a straight line the first number includes both endpoints and the second counts blocks between them. Diagonals use center distance. Click empty space or press Escape to clear.

### Keyboard controls

Press Tab or Shift-Tab to move between controls. Tab to the map or the 3D preview to aim with a crosshair. Moving the mouse hides it. Press an arrow to aim again.

| Action | On the map | In the editor or viewer |
| --- | --- | --- |
| Aim | Arrows move one block. Hold Shift to move ten. | Arrows move 12 pixels. Hold Shift to move one. |
| Zoom at the center | Plus or minus | Plus or minus |
| Pick with Enter or Space | Set the first corner, move and set the opposite corner. In **Polygon** add a corner with each press. | Inspect a block or use the selected tool. For **Box** and **Measure**, pick both endpoints. |
| Turn or tilt | Fixed overhead view | A and D turn. W and S tilt. Each press moves 15 degrees. |
| Reset the view | Tab to **Spawn** or **Origin** and press Enter. | Press Home or use **Fit**. |

Escape cancels an unfinished rectangle. In **Polygon**, Backspace or Delete removes the last point. In a panel, Escape closes it and returns focus to its button. In a confirmation, Tab stays inside the dialog and Escape cancels.

### Plan supplies

- Open **Materials** for the selected layer or the whole build. It starts with the scope matching your current view. Scope stays independent once you choose it. Only included positions count, even when hidden behind other blocks.
- **Blocks** lists what to place. **Raw resources** estimates what to gather from scratch using the [default recipes](specifications/materials.md#choosing-a-conversion). A `?` means there is no known conversion for that item. The whole build can use fewer resources than the layers counted separately because a batch can supply several layers.
- Switch tabs with a click or use Left and Right when a tab has focus. Tab moves into the list for scrolling. Escape closes Materials.
- **Incomplete totals** flags unknown items, survival limits and split objects. Click **Find** to see a block on its layer, then **Next** for another match. On the Blocks tab, expand **Placement notes** for water sources, flowing cells and objects placed on a lower layer.

## Correct the selection

Zoom in to see short gold strokes along the edges of uncertain blocks. They still count toward the build. Click one to inspect it. Under **View options**, choose a **Cross section** along X, Y or Z. Enter a coordinate or move the slider. **Show below** keeps lower blocks in view under a Y section. Close the section with ×.

Choose **Remove** to exclude blocks, or **Add** to bring them back. **Terrain** shows excluded blocks with red pencil marks. Add turns Terrain on. While a tool is active, right-drag to orbit and Shift-drag to pan. Zoom in and start a right-drag on a block to turn around it without painting.

- **Wand** starts on the side you click. Try the face of a wall, a sloping roof, a floor or a patch of ground. On a deck, click from above to include beams and closed hatches level with the planks. On a pitched roof, click between the eaves and the ridge to pick one slope. On a shallow dome, try a tile near the crown. If you get only the flat top, try another tile closer to the center.
- If **Building part** picks only one ring of a steep dome, try **Grow** or set **Match** to **Material family** in **Wand options** and pick again. Turn the model to check the white outline, especially at corners. For a small correction, choose **One block**. You can also match by material, state or solidity, restrict directions and raise the block limit.
- **Grow** includes one ring of neighbors. **Shrink** peels away an edge. Turn on **Add pick** to combine parts or **Subtract pick** to take blocks out of the preview. Click the same button again to return to replacing the preview. You can change the match for the next pick. The **Add** or **Remove** button in the main toolbar decides what happens to the outlined blocks when you choose **Apply**.
- **Brush** edits the visible blocks or decorations along a click or drag. Release to finish a stroke. Escape cancels it.
- **Box** takes two corner clicks or a drag. In **Box options** you can enter the two X, Y, Z positions or use the full range. The selection includes blocks between the corners, even behind the surface.
- Use the active tool's **Material filter** to limit changes to one block type. **Clear override** returns a block to its suggestion. With Wand or Box check the outline and count, then choose **Apply** or **Cancel**.

For a bridge, reveal **Terrain** and look under the deck where its piers meet the banks. Use **Box** with **Add** to restore missing supports. On a low stone crossing, check for missing gravel and stones, then look below the waterline for pools and soil still attached to the path. Set the **Material filter** to Water before removing a pool with **Box**.

**Undo** reverses one stroke or operation. **Redo** restores it. Use Command-Z and Command-Shift-Z, or Control in place of Command. Press Escape to cancel a selection, then again to return to inspection. If you remove everything, add something back before saving.

## Save and reopen a build

**Preview** lets you check the guide and totals, then go back to editing. **Save** opens the saved viewer. Use the pencil beside the name to rename a build. Press Return or click **Save** in the name field to accept the change. Escape or **Cancel** keeps the old name. Renaming a saved build takes effect immediately. If the graphics device fails while you are working, **Retry preview** rebuilds the drawing from memory. You can also choose **Save without thumbnail** to keep edits if the device stays unavailable. Open the saved name to view the build once WebGPU works again. If you leave with unsaved edits, choose **Cancel** to keep working or **Discard** to leave.

Select **Library** to search by name. Each card shows the width × depth × height of the included build. Click its picture or name to view the guide. The card menu offers **Edit**, **Rename** and **Delete**. Edit brings back the entire crop, including excluded blocks, even when the original world is unavailable. Deletion requires confirmation and leaves the world alone. If another tab changed or deleted the build, **Save a copy** keeps your draft as a separate build.

When you close the Mac window or quit with a draft open, **Keep Editing** returns to the draft. Save before quitting if you want to keep it. In the browser, save before closing the tab or stopping the server.

If the Mac app says the window stopped working, choose **Reopen** to return to the library. Open the saved build and check your last change. You may need to repeat edits made since the last save.

### Back up the library

Quit the app first. In Finder, press Shift-Command-G, enter `~/Library/Application Support/Bluecrafting` and copy the whole folder to your backup. The development server keeps its own library in `data/` or the folder set by `BLUECRAFTING_DATA_DIR`. Stop it before copying that folder.

Keep the SQLite database, blueprint files and game cache together. A damaged or missing file leaves a warning on its card. Other cards still work. To recover missing builds in the Mac app, import a copy of the backup. To restore an earlier version of the entire library, quit the app, move the current folder aside and put a complete copy of the backup in its place.

## Limits

- Check foundations, steps, gardens and cliffs before saving. Detection can remove part of a building or leave ground attached. Zoom in and inspect a cross section to check the boundary.
- The [model guide](specifications/rendering.md#fidelity) describes static approximations. A crossed white block has no usable model. Click it to see its name. The missing model does not affect the count.
- Raw resources use a fixed recipe when several conversions are possible. Check **Incomplete totals** for materials that need a separate decision. The guide omits redstone simulation, container contents and inventory tracking.
- Extremely dense crops can exceed the rendering budget even within the selection limits. Go back to the map and reduce the footprint or the height.
