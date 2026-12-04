H21 golden vectors: the five GUI popups (message box, file picker save/load, colour picker, UI keyboard).

cassette_<kind>_<seed>.txt  Host traffic of the Rust popups driving the real C++ widgets over the
                            seeded harness script (Amnesia TDD default skin): "ev" = entry point called by the C++
                            shell (new/event/destroy/...), ">" = host command, "<" = its answer, "=" = entry result;
                            events raised inside a command (combo selection callbacks) nest between ">" and "<".
                            Widget/callback pointers print as order of first appearance. cargo test
                            (gui::h21_tests) replays every file against a mock host that answers from the recording and
                            checks each command and result, without the C++. A second replay enters through the
                            g2_popup C ABI and h21_ffi, records with ohpl_h21_log_start/write and must reproduce
                            the cassette byte for byte.

The C++ harness and digests.txt are retired; see ../H19/README.txt.
