import init, { mount, mount_routes, mount_inbox, mount_lookup, mount_reading, mount_work, mount_spacing, mount_swatches, mount_covers, mount_profile, mount_focus, mount_reveal, mount_dock, mount_motion, mount_regions, mount_adaptive, mount_tints, mount_chapters, mount_orbit, mount_ink, mount_dialogs, mount_shares, mount_notes, mount_levels, mount_grid, mount_gallery, mount_press, mount_scroll, mount_layers, mount_fields, mount_history, mount_cards, mount_photos } from "./pkg/counter.js";

await init();
const screens = {
  "#grid": mount_grid,
  "#gallery": mount_gallery,
  "#levels": mount_levels,
  "#notes": mount_notes,
  "#shares": mount_shares,
  "#dialogs": mount_dialogs,
  "#ink": mount_ink,
  "#orbit": mount_orbit,
  "#chapters": mount_chapters,
  "#tints": mount_tints,
  "#adaptive": mount_adaptive,
  "#regions": mount_regions,
  "#motion": mount_motion,
  "#dock": mount_dock,
  "#reveal": mount_reveal,
  "#focus": mount_focus,
  "#profile": mount_profile,
  "#covers": mount_covers,
  "#swatches": mount_swatches,
  "#spacing": mount_spacing,
  "#work": mount_work,
  "#reading": mount_reading,
  "#lookup": mount_lookup,
  "#inbox": mount_inbox,
  "#press": mount_press,
  "#scroll": mount_scroll,
  "#layers": mount_layers,
  "#cards": mount_cards,
  "#history": mount_history,
  "#fields": mount_fields,
  "#photos": id => mount_photos(id, []),
};
const query = new URLSearchParams(location.search);
const app = query.has("history")
  ? mount_routes("counter", query.get("history") === "details", query.get("address") === "path")
  : (screens[location.hash] ?? mount)("counter");
window.addEventListener("pagehide", event => {
  if (!event.persisted) app.free();
});
