H19 golden vectors: iWidget base (state, hierarchy, message dispatch, callbacks, draw traversal).

base_<seed>.txt  h19_base stdout, recorded from the original C++ iWidget with probe widgets. "w" = widget setup,
                 "cb i m" = callback registered, "op" = one scripted call, "ev" = subclass virtual fired,
                 "cb wN mM" = user callback fired, "=" = result, "s"/"g" = widget state / global position
                 (printed when changed), "sort" = cGuiSet re-sort requested. cargo test (gui::h19_tests)
                 replays every file through h19_widget with a model of the probes and compares every line.

The C++ recording harnesses and the widget trace digests (H19 widgets, H20, H21 digests) are retired: they built
cGuiSkin/cGuiSet through members that are Rust-owned since G1/G2, the C++ is deleted so nothing can be re-recorded,
and Rust-allocated render objects bypass the harness bump arena that fixed the address tie-break in gui/sort.rs.
