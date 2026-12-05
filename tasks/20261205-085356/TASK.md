# Measure on Linux

- STATUS: OPEN
- PRIORITY: 90
- TAGS: perf

Only measured on Apple M4 so far: 26.3 ns wall, 26.6-27.2 ns counter,
27 ns `SystemTime::now`. Run on the EC2 box:

```console
$ git clone -q https://github.com/nabisan/time_now /tmp/time_now
$ cd /tmp/time_now && make bench
```

Record the CPU, kernel and clocksource
(`/sys/devices/system/clocksource/clocksource0/current_clocksource`).
`tsc` and `kvm-clock` are read in the vDSO; `xen` and `hpet` make every
read a syscall.
