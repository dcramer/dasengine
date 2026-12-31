# Margit’s Shed client integration

## Play the first evening

Choose **Margit's Shed (Story)** in a solo yard. Enter defaults to Free Play.
Open the back doors with E and follow the stepping stones to the raised red flag.
Check the mailbox, read Margit's letter and accept Maya's ticket. Use Tab and
Enter on paper, or Esc to put it down.

Maya's Big Tub sits at the **right end** of the shed bench. The tube in the
wooden cradle belongs to you. Read the clipboard and try E and X on the
rear knobs. Hold the right mouse button to inspect the return spot. L cycles
the headlamp. If you put the telescope back on the bench, the clipboard lets
you reinsert and power the loan laser.

Carry the rocker outside first. Fit Maya's tube, remove its cap and use the
9 mm eyepiece for the star test. The clipboard records the steps you took.
Sign there and sleep in the bedroom. Check the mailbox for the result, then
use the order slip beside the clipboard. Sleep again and unpack the delivery
on the bench. The new optic goes in its labelled bay.

The [playthrough](../client/tests/story_ui.rs) exercises these steps with the
real controls, including first light with the new eyepiece.

## Protocol

The browser needs only `telescope_shared`. Send `GuideCommand::pack()` in
`Input.command` once per action. The server owns equipment, time, log entries
and payments. Wait for the replicated state before updating a balance or
showing a delivery.

| Command | Wire value | Result |
| --- | --- | --- |
| `StartStory` | 2300 | Replaces the sole player's sandbox yard with a fresh campaign. Ignored in Story or a multiplayer yard. |
| `CheckMailbox` | 2301 | Lowers the flag. Show `Campaign::mail()` and, for the opening letter, `story::TAG`. |
| `AcceptMission` | 2302 | After opening the letter, Maya's Big Tub arrives at the right end of the bench. |
| `SignTag` | 2303 | Changes `ACTIVE` to `SIGNED`. The verdict waits until sleep. |
| `Sleep` | 2304 | Advances one night, grades a signed job, returns attached gear, and delivers pending orders. |
| `OpenParcel` | 2305 | Unpacks a delivered item into its storage slot. |
| `BeginAgain` | 2306 | Restarts Story, discarding progress. |
| `OrderItem(part as u8)` | 2320 + part | Use the stable part ID from `story::CATALOGUE`, which holds (ID, dollar price) pairs. |

- Use `story::campaign(world)` for `Option<(Entity, Campaign)>`. Absence selects
  Free Play. In Story use `Campaign.cash` alone. The flag is up when
  `mailbox_state == story::UNREAD`. A signed job has no verdict until
  `facts` records `RETURNED` or `PAID` (and optionally `BONUS`). Payment is
  credited at sleep. Reading the envelope again is safe.
- `Campaign::owns(part)` distinguishes missing gear from stored gear. Select
  Maya's tube by `Customer`, and the personal Big Tub by `GearItem.kind`
  without `Customer`. Use `Observing.tube` for an active instrument.
- For the clipboard show `story::TAG` while `job == story::MAYA`.
  `Customer.state & !story::REFOCUSED` is the one-based index in
  `goto_pad::ALIGN_STARS` seen through rings, or zero. The `REFOCUSED` bit
  means the player focused on that star again. Neither is a quality verdict.
- Use the existing physical E and X controls on the three rear knobs.
  The loan laser arrives inserted and powered. Picking up the tube removes it.
  `ToggleLaserInserted` and `ToggleLaserPower` operate on Maya’s tube on the
  bench. Read `TubeCondition.laser` with `INSERTED` and `POWERED`.
- The first sky uses Autumn. The server holds setup time until eyepiece use.
  Later evenings use the campaign epoch in `NightConfig`. Read
  `world.list::<LogPage>(campaign_entity)` for the owner’s observing log.
  Target IDs index `guide::TARGETS`. Tube and optic IDs index `items::PARTS`.
- A nonzero `parcel` reserves one order. `parcel & story::PARCEL_READY`
  indicates delivery. Mask out that bit to recover the part ID.
