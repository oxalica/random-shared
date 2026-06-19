## blocking-fuse

A FUSE that blocks `open(2)` and `read(2)` on files for 1 second.

This is a demonstration that synchronous cancellation of a blocking read is not
always possible, unlike regular sockets or pipes.
So your io-uring runtime cannot just cancel operations in synchronous `drop`,
and get your on-stack buffer back immediately. The buffer must be kept for 1
second until completion no matter what.

Hope your io-uring runtime does not block on cancellation :)
