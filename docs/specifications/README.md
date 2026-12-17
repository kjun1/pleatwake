# Current rules

## Loom and supply

The board has six columns and twelve rows. Coordinates start at the upper left. A draw enters at (2, 0) with its second tile below or to the right. Both cells must fit. Left and right test both cells. Flip swaps unequal tile codes without rotating. Hard drop locks at the lowest legal origin. Soft drop descends one cell or locks if blocked. Only Wait advances the tick and gravity countdown. At zero it performs that same descent decision and resets the countdown. The player requests a tick every 0.1 seconds while active, limiting debt during slow replies.

A row splits on lock and settles by column. Find orthogonally connected equal codes meeting the hero's threshold (Neri 3, Lio 2). Mark all groups before removing any, compact columns, repeat until stable. Cut and Gale both strike but match separately. A corner has neighbors on both axes. A line needs three consecutive tiles.

Each encounter starts a seeded Fisher–Yates bag containing each owned entry once. Draw from the end and refill from current inventory when empty. The next entry is committed before the current lock. A repeated pattern can have distinct entry IDs and powers. [Starting kits](../../content/rules/crew.toml) select heroes, decks, coins and relics. Hero data determines HP, guard cap, puzzle and starting techniques.

## Resolution order

1. Take the intent at the pre-lock count. Repeat the enemy's ordered cycle modulo the sum of its delays. Each lock consumes one count, even after an interrupt or an empty landing.
2. For each wave starting at one, apply each cleared code in tile ID order. Its amount is cleared count × wave. Strike removes enemy HP, guard fills to cap and healing fills to max HP. Emit only positive applied quantities. On wave one with any clear, add entry power once.
3. In ability order, First Shear strikes once for its power on a first-wave strike clear. Bias Cut strikes for power × wave on a guard clear when the intent is due. In acquisition order spend eligible stored relics against a living target. See the [equipment table](../../content/README.md#reward-builds) for triggers and upgrades. Trigger checks use effect families, so Gale also qualifies as a strike.
4. After all waves, enemy death wins immediately. On a due attack, a strike clear first cancels an interruptible intent for free. Otherwise a strike clear with an existing Thread Catch spends it to parry. Otherwise subtract the lesser of guard and damage from both, then subtract remaining damage up to current HP.
5. If both survive, a guard corner can fill an empty Catch, including one just spent. An eligible relic can bank only if empty at lock start. No stacking. Hero death loses before testing the next spawn. A blocked entrance also loses. Otherwise spawn the preview and draw again.

## Travel and inventory

An explicit plan wins over seed modulo the ordered plan count. From starts or the last stop's exits choose an available node. Combat candidates must meet the plan difficulty and upcoming battle count. A seed mixed with the node ID selects among eligible candidates in authored order, independently of bag draws. Elite payouts are explicit. A win pays once. A boss win ends the run. Other wins offer one camp selection, including Keep Pattern if no edit applies.

Add creates an entry, remove prefers a double then the first containing the preferred tile and preserves the last entry. Rebind changes the first eligible different pattern in place. Hone increases one matching copy within its power range. Learn adds a missing technique. Equipment rejects duplicates, conflicts and excess base slots. Upgrades require a base. Dismantling removes dependent upgrades. The accepted offer uses its displayed deck. There is no independent consumable item collection.

Rest and event choices leave immediately. Shop purchases mark stock sold until the free exit. Costs require sufficient coins and at least one surviving HP. Healing is capped. Receipts, HP, wallet and build carry forward. Each new fight resets the board, guard, banks, intent and bag. [Maps and services](../../content/README.md#loadouts-and-travel) list the authored alternatives.

## Persistence and retry

The ordinary player gates both hero and kit by recorded completions or retained unlock IDs. Wins and losses count. The first completion unlocks Outrider. The headless session accepts defined kits independently of a local profile. Retry retains chart and kit and starts a fresh run. A terminal record is deduplicated by voyage token. Discard removes only the active slot. Continue restores a combat save paused. An invalid save stays on disk. See [storage and replay](../architecture/README.md#storage) and [player controls](../PLAY.md).
