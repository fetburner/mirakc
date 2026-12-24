# B-delete (aarch64-small-mem256m-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T21:07:45+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2969600 | 2969600 | 2969600 | 1 |
| idle | cgroup_current | bytes | 171741184 | 171741184 | 171741184 | 1 |
| idle | pss | bytes | 117019648 | 117019648 | 117019648 | 1 |
| idle | rss | bytes | 118759424 | 118759424 | 118759424 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.439 | 0.439 | 0.439 | 1 |
| program_by_id | latency p50 | ms | 0.279 | 0.279 | 0.279 | 1 |
| program_by_id | latency p95 | ms | 0.305 | 0.305 | 0.305 | 1 |
| program_by_id | latency p99 | ms | 0.319 | 0.319 | 0.319 | 1 |
| program_by_id | logical_write_bytes | bytes | 1384457 | 1384457 | 1384457 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3327.848 | 3327.848 | 3327.848 | 1 |
| programs_all | cpu_ms | ms | 53470 | 53470 | 53470 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 59.783 | 59.783 | 59.783 | 1 |
| programs_all | latency p50 | ms | 51.359 | 51.359 | 51.359 | 1 |
| programs_all | latency p95 | ms | 56.555 | 56.555 | 56.555 | 1 |
| programs_all | latency p99 | ms | 58.67 | 58.67 | 58.67 | 1 |
| programs_all | logical_write_bytes | bytes | 20531728912 | 20531728912 | 20531728912 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.392 | 19.392 | 19.392 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.263 | 1.263 | 1.263 | 1 |
| programs_by_service | latency p50 | ms | 1.011 | 1.011 | 1.011 | 1 |
| programs_by_service | latency p95 | ms | 1.134 | 1.134 | 1.134 | 1 |
| programs_by_service | latency p99 | ms | 1.197 | 1.197 | 1.197 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310998809 | 310998809 | 310998809 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 960.548 | 960.548 | 960.548 | 1 |
| record_by_id | cpu_ms | ms | 220 | 220 | 220 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.553 | 0.553 | 0.553 | 1 |
| record_by_id | latency p50 | ms | 0.379 | 0.379 | 0.379 | 1 |
| record_by_id | latency p95 | ms | 0.49 | 0.49 | 0.49 | 1 |
| record_by_id | latency p99 | ms | 0.512 | 0.512 | 0.512 | 1 |
| record_by_id | logical_write_bytes | bytes | 1482931 | 1482931 | 1482931 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2401.327 | 2401.327 | 2401.327 | 1 |
| records_list | cpu_ms | ms | 1140 | 1140 | 1140 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.505 | 1.505 | 1.505 | 1 |
| records_list | latency p50 | ms | 1.286 | 1.286 | 1.286 | 1 |
| records_list | latency p95 | ms | 1.417 | 1.417 | 1.417 | 1 |
| records_list | latency p99 | ms | 1.455 | 1.455 | 1.455 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 753.518 | 753.518 | 753.518 | 1 |
| schedule_add | cpu_ms | ms | 760 | 760 | 760 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.424 | 4.424 | 4.424 | 1 |
| schedule_add | latency p50 | ms | 1.644 | 1.644 | 1.644 | 1 |
| schedule_add | latency p95 | ms | 1.934 | 1.934 | 1.934 | 1 |
| schedule_add | latency p99 | ms | 2.127 | 2.127 | 2.127 | 1 |
| schedule_add | logical_write_bytes | bytes | 76657865 | 76657865 | 76657865 | 1 |
| schedule_add | physical_write_bytes | bytes | 82718720 | 82718720 | 82718720 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 588.712 | 588.712 | 588.712 | 1 |
| schedule_delete | cpu_ms | ms | 700 | 700 | 700 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 2.447 | 2.447 | 2.447 | 1 |
| schedule_delete | latency p50 | ms | 1.449 | 1.449 | 1.449 | 1 |
| schedule_delete | latency p95 | ms | 1.748 | 1.748 | 1.748 | 1 |
| schedule_delete | latency p99 | ms | 1.922 | 1.922 | 1.922 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70691404 | 70691404 | 70691404 | 1 |
| schedule_delete | physical_write_bytes | bytes | 78876672 | 78876672 | 78876672 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 666.941 | 666.941 | 666.941 | 1 |
| schedules_list | cpu_ms | ms | 140 | 140 | 140 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 1.387 | 1.387 | 1.387 | 1 |
| schedules_list | latency p50 | ms | 0.332 | 0.332 | 0.332 | 1 |
| schedules_list | latency p95 | ms | 0.362 | 0.362 | 0.362 | 1 |
| schedules_list | latency p99 | ms | 0.38 | 0.38 | 0.38 | 1 |
| schedules_list | logical_write_bytes | bytes | 14551000 | 14551000 | 14551000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2812.317 | 2812.317 | 2812.317 | 1 |
| startup | data_ready max | ms | 1525.971 | 1525.971 | 1525.971 | 1 |
| startup | data_ready p50 | ms | 876.736 | 876.736 | 876.736 | 1 |
| startup | http_ready max | ms | 724.301 | 724.301 | 724.301 | 1 |
| startup | http_ready p50 | ms | 222.26 | 222.26 | 222.26 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 63570 | 63570 | 63570 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 230604800 | 230604800 | 230604800 | 1 |
