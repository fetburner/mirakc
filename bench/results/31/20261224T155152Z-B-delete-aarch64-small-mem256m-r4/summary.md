# B-delete (aarch64-small-mem256m-r4)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:51:52+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2985984 | 2985984 | 2985984 | 1 |
| idle | cgroup_current | bytes | 171819008 | 171819008 | 171819008 | 1 |
| idle | pss | bytes | 117066752 | 117066752 | 117066752 | 1 |
| idle | rss | bytes | 118808576 | 118808576 | 118808576 | 1 |
| program_by_id | cpu_ms | ms | 90 | 90 | 90 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.409 | 0.409 | 0.409 | 1 |
| program_by_id | latency p50 | ms | 0.284 | 0.284 | 0.284 | 1 |
| program_by_id | latency p95 | ms | 0.317 | 0.317 | 0.317 | 1 |
| program_by_id | latency p99 | ms | 0.329 | 0.329 | 0.329 | 1 |
| program_by_id | logical_write_bytes | bytes | 1385868 | 1385868 | 1385868 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3247.832 | 3247.832 | 3247.832 | 1 |
| programs_all | cpu_ms | ms | 54630 | 54630 | 54630 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 63.864 | 63.864 | 63.864 | 1 |
| programs_all | latency p50 | ms | 52.322 | 52.322 | 52.322 | 1 |
| programs_all | latency p95 | ms | 57.28 | 57.28 | 57.28 | 1 |
| programs_all | latency p99 | ms | 59.45 | 59.45 | 59.45 | 1 |
| programs_all | logical_write_bytes | bytes | 20531752640 | 20531752640 | 20531752640 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.994 | 18.994 | 18.994 | 1 |
| programs_by_service | cpu_ms | ms | 800 | 800 | 800 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.893 | 1.893 | 1.893 | 1 |
| programs_by_service | latency p50 | ms | 0.994 | 0.994 | 0.994 | 1 |
| programs_by_service | latency p95 | ms | 1.085 | 1.085 | 1.085 | 1 |
| programs_by_service | latency p99 | ms | 1.118 | 1.118 | 1.118 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311216816 | 311216816 | 311216816 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 975.614 | 975.614 | 975.614 | 1 |
| record_by_id | cpu_ms | ms | 240 | 240 | 240 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.559 | 0.559 | 0.559 | 1 |
| record_by_id | latency p50 | ms | 0.422 | 0.422 | 0.422 | 1 |
| record_by_id | latency p95 | ms | 0.502 | 0.502 | 0.502 | 1 |
| record_by_id | latency p99 | ms | 0.533 | 0.533 | 0.533 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477959 | 1477959 | 1477959 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2205.926 | 2205.926 | 2205.926 | 1 |
| records_list | cpu_ms | ms | 1210 | 1210 | 1210 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.601 | 1.601 | 1.601 | 1 |
| records_list | latency p50 | ms | 1.381 | 1.381 | 1.381 | 1 |
| records_list | latency p95 | ms | 1.479 | 1.479 | 1.479 | 1 |
| records_list | latency p99 | ms | 1.513 | 1.513 | 1.513 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 706.718 | 706.718 | 706.718 | 1 |
| schedule_add | cpu_ms | ms | 780 | 780 | 780 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 3.789 | 3.789 | 3.789 | 1 |
| schedule_add | latency p50 | ms | 1.653 | 1.653 | 1.653 | 1 |
| schedule_add | latency p95 | ms | 1.908 | 1.908 | 1.908 | 1 |
| schedule_add | latency p99 | ms | 2.08 | 2.08 | 2.08 | 1 |
| schedule_add | logical_write_bytes | bytes | 77149221 | 77149221 | 77149221 | 1 |
| schedule_add | physical_write_bytes | bytes | 83156992 | 83156992 | 83156992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 588.59 | 588.59 | 588.59 | 1 |
| schedule_delete | cpu_ms | ms | 740 | 740 | 740 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 4.684 | 4.684 | 4.684 | 1 |
| schedule_delete | latency p50 | ms | 1.496 | 1.496 | 1.496 | 1 |
| schedule_delete | latency p95 | ms | 1.738 | 1.738 | 1.738 | 1 |
| schedule_delete | latency p99 | ms | 1.867 | 1.867 | 1.867 | 1 |
| schedule_delete | logical_write_bytes | bytes | 71143892 | 71143892 | 71143892 | 1 |
| schedule_delete | physical_write_bytes | bytes | 79327232 | 79327232 | 79327232 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 645.29 | 645.29 | 645.29 | 1 |
| schedules_list | cpu_ms | ms | 130 | 130 | 130 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.473 | 0.473 | 0.473 | 1 |
| schedules_list | latency p50 | ms | 0.332 | 0.332 | 0.332 | 1 |
| schedules_list | latency p95 | ms | 0.371 | 0.371 | 0.371 | 1 |
| schedules_list | latency p99 | ms | 0.386 | 0.386 | 0.386 | 1 |
| schedules_list | logical_write_bytes | bytes | 12765000 | 12765000 | 12765000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2809.95 | 2809.95 | 2809.95 | 1 |
| startup | data_ready max | ms | 480.987 | 480.987 | 480.987 | 1 |
| startup | data_ready p50 | ms | 468.223 | 468.223 | 468.223 | 1 |
| startup | http_ready max | ms | 61.305 | 61.305 | 61.305 | 1 |
| startup | http_ready p50 | ms | 52.112 | 52.112 | 52.112 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 250 | 250 | 250 | 1 |
| whole_run | cpu_ms | ms | 65010 | 65010 | 65010 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 225890304 | 225890304 | 225890304 | 1 |
