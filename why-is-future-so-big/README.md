## Why is my future so big?

I don't know, but as the time of writing, the program prints `1112`, which seems not so bad.
In some of my HTTP client programs, the top-level future easily bloats to 10KB or more.

Hope you don't moving these `Future`s around, or trying to `map`/`map_err` them,
or wrapping them in another `async fn` (which can probably `memcpy` and bloat more).
