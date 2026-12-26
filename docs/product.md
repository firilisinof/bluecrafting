# Product brief

A player wants to rebuild a structure from a downloaded Minecraft world in survival, one block at a time. The app should answer three questions quickly.

- Which blocks belong to this building?
- What goes at this position on the current layer?
- What do I need to bring or gather?

[BuildGuides](https://buildguides.net/) is a reference for inspecting a model and working layer by layer. Here the player supplies the world and defines the buildings.

## A complete session

1. **Find the build.** Open an unmodified vanilla Java 1.21 world folder or ZIP on the Mac. Explore the top-down map from spawn, or jump to known coordinates. Draw a rough boundary around the academy.
2. **Inspect the extraction.** Review the suggested structure in 3D. Hide the cliff, restore a misclassified basement and keep an intentional courtyard garden. Compare the result with the original crop. Save the academy.
3. **Choose a smaller build.** With the original world no longer attached, open the saved academy. Define the Grand Library and a neighboring tower by hand. Inspect each part separately or combine them. A shared wall appears once in the combined selection.
4. **Plan supplies.** Read dimensions and item quantities for the selected building. Inspect the raw resources, intermediate recipes, production batches, fuel and leftovers. Change the crafting method and check the new total.
5. **Build by hand.** Choose an entrance block as the anchor, enter destination coordinates and rotate the plan. Inspect the whole model, step through cutaways and switch to a one-block-per-cell grid. Pick a stair to see its material, destination and orientation. Measure the gap between walls.
6. **Return later.** Reopen the library, recover excluded blocks inside the retained crop and revise selections without relying on the original world. The source world remains unchanged.

## Delivery boundaries

| Included | Outside this release |
| --- | --- |
| Desktop browser on the same Mac as the local app | Phones, tablets, LAN access, remote hosting and public sharing |
| Vanilla Java 1.21 Overworld folder and ZIP input | URL imports, Bedrock, modded content, custom dimensions, newer save formats and schematic interchange |
| Structural blocks, interiors, hidden geometry, fluids, signs, banners, paintings, frames and armor stands | Container inventories, creatures, command execution and redstone simulation |
| User-directed extraction and manually named substructures | Automatic subdivision, changing the source world and building in game |
| 3D model, cutaways, grid, measurements and survival material planning | Multiplayer integration, player accounts, task checkoffs for players and inventory monitoring |

The [benchmark world](https://www.planetminecraft.com/project/raya-lucaria-academy-inspired-build/) is Ryuunin's Raya Lucaria Academy. The listing describes a Java 1.21 build set in a world containing a cliff, swamp and neighboring buildings. These make selection quality as important as frame rate. Use a private copy for evaluation. Keep it outside the repository.

## Success criteria

A player can reconstruct a chosen part with the correct block states and placement coordinates, account for shared materials and revise an erroneous extraction. A large build must remain navigable when zoomed in or sliced. A missing chunk, unsupported model or unresolved crafting route must be visible to the player. The [verification plan](verification.md) describes how to test these claims.

See the [roadmap](roadmap.md) for implementation order and [decision record](decisions/README.md) for scope changes.
