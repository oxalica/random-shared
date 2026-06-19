Benchmarking platform:
- AMD Ryzen 5700G (8C16T, x86_64-unknown-linux-gnu)
- rustc 1.95.0
- Linux 6.18.32 (NixOS unstable)

## `alloc`


### noop, slab

<details>
<summary>Results</summary>

```
noop-64-rand            time:   [2.5118 ns 2.5153 ns 2.5196 ns]
Found 3 outliers among 100 measurements (3.00%)
  2 (2.00%) high mild
  1 (1.00%) high severe

noop-64-seq             time:   [2.2016 ns 2.2088 ns 2.2187 ns]
Found 3 outliers among 100 measurements (3.00%)
  2 (2.00%) high mild
  1 (1.00%) high severe

noop-1024-rand          time:   [2.5132 ns 2.5231 ns 2.5367 ns]
Found 16 outliers among 100 measurements (16.00%)
  8 (8.00%) high mild
  8 (8.00%) high severe

noop-1024-seq           time:   [2.1955 ns 2.1997 ns 2.2067 ns]
Found 5 outliers among 100 measurements (5.00%)
  4 (4.00%) high mild
  1 (1.00%) high severe

noop-65536-rand         time:   [2.6613 ns 2.6676 ns 2.6753 ns]
Found 9 outliers among 100 measurements (9.00%)
  5 (5.00%) high mild
  4 (4.00%) high severe

noop-65536-seq          time:   [1.9526 ns 1.9687 ns 1.9885 ns]
Found 23 outliers among 100 measurements (23.00%)
  23 (23.00%) high severe

slab-1w-64-rand         time:   [3.6490 ns 3.6523 ns 3.6561 ns]
Found 5 outliers among 100 measurements (5.00%)
  1 (1.00%) high mild
  4 (4.00%) high severe

slab-1w-64-seq          time:   [3.4763 ns 3.4783 ns 3.4805 ns]
Found 11 outliers among 100 measurements (11.00%)
  3 (3.00%) low mild
  1 (1.00%) high mild
  7 (7.00%) high severe

slab-4w-64-rand         time:   [3.9639 ns 3.9803 ns 4.0017 ns]
Found 16 outliers among 100 measurements (16.00%)
  1 (1.00%) high mild
  15 (15.00%) high severe

slab-4w-64-seq          time:   [4.3632 ns 4.3975 ns 4.4362 ns]
Found 9 outliers among 100 measurements (9.00%)
  4 (4.00%) high mild
  5 (5.00%) high severe

slab-8w-64-rand         time:   [4.2147 ns 4.2205 ns 4.2272 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

slab-8w-64-seq          time:   [4.5198 ns 4.5565 ns 4.5981 ns]
Found 12 outliers among 100 measurements (12.00%)
  7 (7.00%) high mild
  5 (5.00%) high severe


slab-1w-1024-rand       time:   [4.0056 ns 4.0414 ns 4.0704 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

slab-1w-1024-seq        time:   [3.6341 ns 3.6356 ns 3.6374 ns]
Found 12 outliers among 100 measurements (12.00%)
  1 (1.00%) low severe
  1 (1.00%) low mild
  4 (4.00%) high mild
  6 (6.00%) high severe

slab-4w-1024-rand       time:   [4.6208 ns 4.6435 ns 4.6659 ns]

slab-4w-1024-seq        time:   [6.4065 ns 6.4293 ns 6.4514 ns]
Found 4 outliers among 100 measurements (4.00%)
  4 (4.00%) low mild

slab-8w-1024-rand       time:   [5.5513 ns 5.5932 ns 5.6393 ns]

slab-8w-1024-seq        time:   [6.3044 ns 6.3816 ns 6.4513 ns]

slab-1w-65536-rand      time:   [8.5427 ns 8.5624 ns 8.5797 ns]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) high severe

slab-1w-65536-seq       time:   [3.6218 ns 3.6259 ns 3.6303 ns]
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) high mild
  1 (1.00%) high severe

slab-4w-65536-rand      time:   [10.812 ns 10.819 ns 10.828 ns]
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) high mild
  3 (3.00%) high severe

slab-4w-65536-seq       time:   [5.2231 ns 5.2436 ns 5.2659 ns]

slab-8w-65536-rand      time:   [11.970 ns 12.004 ns 12.046 ns]
Found 7 outliers among 100 measurements (7.00%)
  2 (2.00%) high mild
  5 (5.00%) high severe

slab-8w-65536-seq       time:   [5.3730 ns 5.3980 ns 5.4268 ns]
Found 17 outliers among 100 measurements (17.00%)
  17 (17.00%) high mild
```

</details>


### glibc

<details>
<summary>Results</summary>

```
global-1w-64-rand       time:   [8.4074 ns 8.4133 ns 8.4199 ns]
Found 8 outliers among 100 measurements (8.00%)
  1 (1.00%) low mild
  4 (4.00%) high mild
  3 (3.00%) high severe

global-1w-64-seq        time:   [7.1214 ns 7.1771 ns 7.2429 ns]
Found 17 outliers among 100 measurements (17.00%)
  1 (1.00%) high mild
  16 (16.00%) high severe

global-4w-64-rand       time:   [9.1241 ns 9.1277 ns 9.1314 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high severe

global-4w-64-seq        time:   [8.3696 ns 8.5107 ns 8.6813 ns]

global-8w-64-rand       time:   [9.3576 ns 9.3607 ns 9.3641 ns]
Found 5 outliers among 100 measurements (5.00%)
  2 (2.00%) low mild
  2 (2.00%) high mild
  1 (1.00%) high severe

global-8w-64-seq        time:   [8.7969 ns 8.8284 ns 8.8529 ns]

global-1w-1024-rand     time:   [8.4523 ns 8.4577 ns 8.4641 ns]
Found 11 outliers among 100 measurements (11.00%)
  2 (2.00%) high mild
  9 (9.00%) high severe

global-1w-1024-seq      time:   [7.7948 ns 7.8550 ns 7.9013 ns]

global-4w-1024-rand     time:   [9.2349 ns 9.2420 ns 9.2499 ns]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) high mild

global-4w-1024-seq      time:   [8.3500 ns 8.4236 ns 8.5054 ns]

global-8w-1024-rand     time:   [9.5308 ns 9.5524 ns 9.5805 ns]
Found 3 outliers among 100 measurements (3.00%)
  1 (1.00%) high mild
  2 (2.00%) high severe

global-8w-1024-seq      time:   [8.7332 ns 8.7681 ns 8.7961 ns]

global-1w-65536-rand    time:   [16.691 ns 17.208 ns 17.702 ns]

global-1w-65536-seq     time:   [7.2852 ns 7.3431 ns 7.4116 ns]
Found 25 outliers among 100 measurements (25.00%)
  12 (12.00%) low mild
  2 (2.00%) high mild
  11 (11.00%) high severe

global-4w-65536-rand    time:   [18.294 ns 18.446 ns 18.598 ns]

global-4w-65536-seq     time:   [8.2630 ns 8.2959 ns 8.3376 ns]
Found 18 outliers among 100 measurements (18.00%)
  5 (5.00%) high mild
  13 (13.00%) high severe

global-8w-65536-rand    time:   [17.862 ns 17.936 ns 18.005 ns]
Found 6 outliers among 100 measurements (6.00%)
  4 (4.00%) high mild
  2 (2.00%) high severe

global-8w-65536-seq     time:   [8.5579 ns 8.5615 ns 8.5656 ns]
Found 10 outliers among 100 measurements (10.00%)
  1 (1.00%) low mild
  6 (6.00%) high mild
  3 (3.00%) high severe
```

</details>

### mimalloc

<details>
<summary>Results</summary>

```
global-1w-64-rand       time:   [6.2483 ns 6.3476 ns 6.4643 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

global-1w-64-seq        time:   [4.8206 ns 4.8519 ns 4.8897 ns]
Found 18 outliers among 100 measurements (18.00%)
  15 (15.00%) high mild
  3 (3.00%) high severe

global-4w-64-rand       time:   [6.7579 ns 6.8217 ns 6.9048 ns]

global-4w-64-seq        time:   [5.4676 ns 5.5152 ns 5.5655 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

global-8w-64-rand       time:   [9.0737 ns 9.1355 ns 9.1985 ns]

global-8w-64-seq        time:   [8.4239 ns 8.5733 ns 8.7232 ns]
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) low mild
  2 (2.00%) high mild
  1 (1.00%) high severe

global-1w-1024-rand     time:   [6.3286 ns 6.4084 ns 6.4970 ns]

global-1w-1024-seq      time:   [4.8447 ns 4.9028 ns 4.9724 ns]
Found 14 outliers among 100 measurements (14.00%)
  14 (14.00%) high mild

global-4w-1024-rand     time:   [6.5751 ns 6.6529 ns 6.7545 ns]

global-4w-1024-seq      time:   [5.9819 ns 6.1711 ns 6.3728 ns]
Found 16 outliers among 100 measurements (16.00%)
  16 (16.00%) high mild

global-8w-1024-rand     time:   [9.1806 ns 9.2207 ns 9.2647 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) low mild

global-8w-1024-seq      time:   [7.2212 ns 7.5849 ns 8.0003 ns]
Found 7 outliers among 100 measurements (7.00%)
  7 (7.00%) high mild

global-1w-65536-rand    time:   [9.1908 ns 9.2006 ns 9.2116 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

global-1w-65536-seq     time:   [5.3112 ns 5.3914 ns 5.4654 ns]

global-4w-65536-rand    time:   [12.604 ns 12.705 ns 12.831 ns]
Found 17 outliers among 100 measurements (17.00%)
  17 (17.00%) high mild

global-4w-65536-seq     time:   [5.8473 ns 5.8963 ns 5.9434 ns]

global-8w-65536-rand    time:   [15.140 ns 15.284 ns 15.436 ns]
Found 5 outliers among 100 measurements (5.00%)
  5 (5.00%) high mild

global-8w-65536-seq     time:   [8.4839 ns 9.0435 ns 9.6456 ns]
Found 17 outliers among 100 measurements (17.00%)
  17 (17.00%) high mild
```

</details>

### jemalloc

<details>
<summary>Results</summary>

```
global-1w-64-rand       time:   [6.2624 ns 6.3291 ns 6.3889 ns]

global-1w-64-seq        time:   [5.0103 ns 5.0683 ns 5.1219 ns]
Found 2 outliers among 100 measurements (2.00%)
  2 (2.00%) high severe

global-4w-64-rand       time:   [5.7902 ns 5.8085 ns 5.8316 ns]
Found 12 outliers among 100 measurements (12.00%)
  4 (4.00%) low mild
  2 (2.00%) high mild
  6 (6.00%) high severe

global-4w-64-seq        time:   [5.7801 ns 5.8555 ns 5.9138 ns]

global-8w-64-rand       time:   [6.3628 ns 6.4371 ns 6.5218 ns]

global-8w-64-seq        time:   [5.1945 ns 5.2538 ns 5.3077 ns]

global-1w-1024-rand     time:   [5.8715 ns 5.9295 ns 6.0031 ns]

global-1w-1024-seq      time:   [4.9083 ns 4.9112 ns 4.9159 ns]
Found 11 outliers among 100 measurements (11.00%)
  3 (3.00%) high mild
  8 (8.00%) high severe

global-4w-1024-rand     time:   [5.9134 ns 5.9578 ns 6.0097 ns]

global-4w-1024-seq      time:   [5.4418 ns 5.4663 ns 5.4852 ns]

global-8w-1024-rand     time:   [6.6963 ns 6.7176 ns 6.7334 ns]

global-8w-1024-seq      time:   [5.0951 ns 5.1580 ns 5.2191 ns]
Found 18 outliers among 100 measurements (18.00%)
  6 (6.00%) low mild
  12 (12.00%) high severe

global-1w-65536-rand    time:   [7.0622 ns 7.0653 ns 7.0686 ns]

global-1w-65536-seq     time:   [5.1071 ns 5.1601 ns 5.2118 ns]

global-4w-65536-rand    time:   [7.4460 ns 7.4500 ns 7.4546 ns]
Found 3 outliers among 100 measurements (3.00%)
  1 (1.00%) high mild
  2 (2.00%) high severe

global-4w-65536-seq     time:   [5.2370 ns 5.2966 ns 5.3582 ns]
Found 3 outliers among 100 measurements (3.00%)
  3 (3.00%) high mild

global-8w-65536-rand    time:   [7.9099 ns 7.9403 ns 7.9826 ns]
Found 8 outliers among 100 measurements (8.00%)
  4 (4.00%) high mild
  4 (4.00%) high severe

global-8w-65536-seq     time:   [5.6839 ns 5.7959 ns 5.9052 ns]
```

</details>

## `sync`

<details>
<summary>Results</summary>

```
amo-add-avg-t1          time:   [1.7026 ns 1.7048 ns 1.7069 ns]
Found 15 outliers among 100 measurements (15.00%)
  2 (2.00%) low mild
  1 (1.00%) high mild
  12 (12.00%) high severe

amo-add-max-t1          time:   [1.7092 ns 1.7118 ns 1.7146 ns]
Found 9 outliers among 100 measurements (9.00%)
  5 (5.00%) high mild
  4 (4.00%) high severe

amo-or-avg-t1           time:   [1.9850 ns 1.9912 ns 1.9972 ns]
Found 3 outliers among 100 measurements (3.00%)
  3 (3.00%) high severe

amo-or-max-t1           time:   [1.9898 ns 1.9947 ns 1.9994 ns]
Found 6 outliers among 100 measurements (6.00%)
  1 (1.00%) low mild
  3 (3.00%) high mild
  2 (2.00%) high severe

mutex-avg-t1            time:   [3.6206 ns 3.6229 ns 3.6255 ns]
Found 18 outliers among 100 measurements (18.00%)
  8 (8.00%) high mild
  10 (10.00%) high severe

mutex-max-t1            time:   [3.6070 ns 3.6101 ns 3.6137 ns]
Found 14 outliers among 100 measurements (14.00%)
  7 (7.00%) high mild
  7 (7.00%) high severe

spin-avg-t1             time:   [2.6805 ns 2.6815 ns 2.6826 ns]
Found 13 outliers among 100 measurements (13.00%)
  2 (2.00%) high mild
  11 (11.00%) high severe

spin-max-t1             time:   [2.7057 ns 2.7122 ns 2.7204 ns]
Found 6 outliers among 100 measurements (6.00%)
  5 (5.00%) high mild
  1 (1.00%) high severe

unsync-avg-t1           time:   [1.7008 ns 1.7058 ns 1.7106 ns]
Found 9 outliers among 100 measurements (9.00%)
  2 (2.00%) low mild
  4 (4.00%) high mild
  3 (3.00%) high severe

unsync-max-t1           time:   [1.6957 ns 1.7016 ns 1.7072 ns]
Found 7 outliers among 100 measurements (7.00%)
  2 (2.00%) low mild
  4 (4.00%) high mild
  1 (1.00%) high severe

amo-add-avg-t2          time:   [20.318 ns 20.412 ns 20.500 ns]
Found 9 outliers among 100 measurements (9.00%)
  1 (1.00%) low severe
  2 (2.00%) low mild
  3 (3.00%) high mild
  3 (3.00%) high severe

amo-add-max-t2          time:   [16.980 ns 17.137 ns 17.315 ns]
Found 12 outliers among 100 measurements (12.00%)
  1 (1.00%) low mild
  7 (7.00%) high mild
  4 (4.00%) high severe

amo-or-avg-t2           time:   [29.439 ns 29.635 ns 29.820 ns]
Found 8 outliers among 100 measurements (8.00%)
  6 (6.00%) low mild
  2 (2.00%) high mild

amo-or-max-t2           time:   [32.863 ns 33.165 ns 33.503 ns]
Found 9 outliers among 100 measurements (9.00%)
  2 (2.00%) low mild
  6 (6.00%) high mild
  1 (1.00%) high severe

mutex-avg-t2            time:   [30.067 ns 30.718 ns 31.306 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) low mild

mutex-max-t2            time:   [29.429 ns 30.296 ns 31.081 ns]

spin-avg-t2             time:   [43.763 ns 44.663 ns 45.611 ns]
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) high mild
  1 (1.00%) high severe

spin-max-t2             time:   [43.458 ns 44.211 ns 45.023 ns]
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) low severe
  1 (1.00%) high mild

unsync-avg-t2           time:   [15.780 ns 16.135 ns 16.477 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) low mild

unsync-max-t2           time:   [12.904 ns 13.240 ns 13.549 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) low severe

amo-add-avg-t8          time:   [80.386 ns 80.513 ns 80.643 ns]
Found 9 outliers among 100 measurements (9.00%)
  2 (2.00%) low severe
  3 (3.00%) low mild
  3 (3.00%) high mild
  1 (1.00%) high severe

amo-add-max-t8          time:   [87.127 ns 87.420 ns 87.746 ns]
Found 11 outliers among 100 measurements (11.00%)
  1 (1.00%) low severe
  1 (1.00%) low mild
  5 (5.00%) high mild
  4 (4.00%) high severe

amo-or-avg-t8           time:   [127.74 ns 128.39 ns 128.93 ns]
Found 11 outliers among 100 measurements (11.00%)
  6 (6.00%) low severe
  4 (4.00%) low mild
  1 (1.00%) high severe

amo-or-max-t8           time:   [134.09 ns 134.66 ns 135.17 ns]
Found 18 outliers among 100 measurements (18.00%)
  7 (7.00%) low severe
  10 (10.00%) low mild
  1 (1.00%) high severe

mutex-avg-t8            time:   [208.55 ns 210.02 ns 211.49 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) low mild

mutex-max-t8            time:   [216.67 ns 217.68 ns 218.65 ns]
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high severe

spin-avg-t8             time:   [730.92 ns 733.73 ns 736.12 ns]
Found 11 outliers among 100 measurements (11.00%)
  7 (7.00%) low severe
  2 (2.00%) low mild
  2 (2.00%) high severe

spin-max-t8             time:   [735.83 ns 738.64 ns 741.57 ns]
Found 6 outliers among 100 measurements (6.00%)
  1 (1.00%) low severe
  2 (2.00%) low mild
  3 (3.00%) high severe

unsync-avg-t8           time:   [64.727 ns 65.111 ns 65.469 ns]
Found 9 outliers among 100 measurements (9.00%)
  2 (2.00%) low severe
  6 (6.00%) low mild
  1 (1.00%) high mild

unsync-max-t8           time:   [66.255 ns 66.488 ns 66.700 ns]
Found 8 outliers among 100 measurements (8.00%)
  2 (2.00%) low severe
  6 (6.00%) low mild

amo-add-avg-t16         time:   [197.61 ns 200.19 ns 202.34 ns]
Found 10 outliers among 100 measurements (10.00%)
  2 (2.00%) low severe
  7 (7.00%) low mild
  1 (1.00%) high mild

amo-add-max-t16         time:   [205.95 ns 206.55 ns 207.04 ns]
Found 19 outliers among 100 measurements (19.00%)
  13 (13.00%) low severe
  4 (4.00%) low mild
  2 (2.00%) high severe

amo-or-avg-t16          time:   [234.75 ns 236.13 ns 237.34 ns]
Found 20 outliers among 100 measurements (20.00%)
  15 (15.00%) low severe
  5 (5.00%) low mild

amo-or-max-t16          time:   [243.11 ns 243.46 ns 243.81 ns]
Found 11 outliers among 100 measurements (11.00%)
  4 (4.00%) low severe
  4 (4.00%) low mild
  2 (2.00%) high mild
  1 (1.00%) high severe

mutex-avg-t16           time:   [501.34 ns 502.07 ns 502.72 ns]
Found 8 outliers among 100 measurements (8.00%)
  4 (4.00%) low severe
  4 (4.00%) low mild

mutex-max-t16           time:   [495.41 ns 496.00 ns 496.56 ns]
Found 6 outliers among 100 measurements (6.00%)
  3 (3.00%) low severe
  1 (1.00%) low mild
  1 (1.00%) high mild
  1 (1.00%) high severe

spin-avg-t16            time:   [3.4481 µs 3.5123 µs 3.5722 µs]
Found 8 outliers among 100 measurements (8.00%)
  3 (3.00%) low severe
  4 (4.00%) low mild
  1 (1.00%) high severe

spin-max-t16            time:   [3.6464 µs 3.6902 µs 3.7301 µs]
Found 10 outliers among 100 measurements (10.00%)
  5 (5.00%) low severe
  4 (4.00%) low mild
  1 (1.00%) high mild

unsync-avg-t16          time:   [119.99 ns 121.25 ns 122.53 ns]
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) low severe
  1 (1.00%) low mild

unsync-max-t16          time:   [136.57 ns 137.39 ns 138.14 ns]
```

</details>

## `thread_unique_id`

<details>
<summary>Results</summary>

```
background              time:   [1.1230 ns 1.1233 ns 1.1237 ns]
Found 9 outliers among 100 measurements (9.00%)
  6 (6.00%) high mild
  3 (3.00%) high severe

gettid                  time:   [253.63 ns 253.95 ns 254.27 ns]
Found 3 outliers among 100 measurements (3.00%)
  3 (3.00%) high mild

thread_local_ptr        time:   [1.3511 ns 1.3519 ns 1.3528 ns]
Found 14 outliers among 100 measurements (14.00%)
  3 (3.00%) high mild
  11 (11.00%) high severe
```

</details>
