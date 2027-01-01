A `.CT` file is a Cheat Engine table. It holds controls, values and sometimes scripts for a specific game. Impulse runs it in the background using **Cheat Engine 7.7 or newer**.

## Import your first table

Enable **CE tables** in **Settings > Sources**. Choose your Cheat Engine folder if asked. Open the game and select **CE tables**.

![CE tables beside Wand trainers](images/tables.webp)

Click **Import table** or drop the `.CT` file onto the window.

![Import table on a game with no table yet](images/import.webp)

Check the import summary. Entries marked **Not supported** won't work. Some entries require a parent to be on first.

**Only use tables you trust.** Lua can run code on your PC. If you're unsure about a table's scripts, choose **Keep them off**.

Click **Start game** or use your usual launcher. Once the game is running, click **Attach** to unlock the table's controls.

## Update a table without losing your hotkeys

Stop the trainer. In **Settings > Sources**, find the table under **Cheat Engine** and choose **Replace with a newer file**. Pick the new `.CT`, check which mods match and click **Replace**. Only matching mods keep their hotkeys, pins and collections.

## Use a table alongside Wand

Start the Wand trainer first. Switch to **CE tables**, click **Attach** and confirm. Both stay active when you switch tabs, including their [hotkeys](Hotkeys-and-collections.md). Avoid changing the same value in both.
