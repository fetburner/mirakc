# B-wal (aarch64-large-r3)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T14:26:01+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 27283456 | 27283456 | 27283456 | 1 |
| idle | cgroup_current | bytes | 273960960 | 273960960 | 273960960 | 1 |
| idle | pss | bytes | 163333120 | 163333120 | 163333120 | 1 |
| idle | rss | bytes | 165072896 | 165072896 | 165072896 | 1 |
| program_by_id | cpu_ms | ms | 100 | 100 | 100 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.465 | 0.465 | 0.465 | 1 |
| program_by_id | latency p50 | ms | 0.301 | 0.301 | 0.301 | 1 |
| program_by_id | latency p95 | ms | 0.334 | 0.334 | 0.334 | 1 |
| program_by_id | latency p99 | ms | 0.356 | 0.356 | 0.356 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393993 | 1393993 | 1393993 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3078.262 | 3078.262 | 3078.262 | 1 |
| programs_all | cpu_ms | ms | 55300 | 55300 | 55300 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 65.709 | 65.709 | 65.709 | 1 |
| programs_all | latency p50 | ms | 52.686 | 52.686 | 52.686 | 1 |
| programs_all | latency p95 | ms | 59.347 | 59.347 | 59.347 | 1 |
| programs_all | latency p99 | ms | 61.414 | 61.414 | 61.414 | 1 |
| programs_all | logical_write_bytes | bytes | 20531743296 | 20531743296 | 20531743296 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 18.761 | 18.761 | 18.761 | 1 |
| programs_by_service | cpu_ms | ms | 940 | 940 | 940 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.46 | 1.46 | 1.46 | 1 |
| programs_by_service | latency p50 | ms | 1.147 | 1.147 | 1.147 | 1 |
| programs_by_service | latency p95 | ms | 1.28 | 1.28 | 1.28 | 1 |
| programs_by_service | latency p99 | ms | 1.345 | 1.345 | 1.345 | 1 |
| programs_by_service | logical_write_bytes | bytes | 311213670 | 311213670 | 311213670 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 852.162 | 852.162 | 852.162 | 1 |
| record_by_id | cpu_ms | ms | 250 | 250 | 250 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.61 | 0.61 | 0.61 | 1 |
| record_by_id | latency p50 | ms | 0.424 | 0.424 | 0.424 | 1 |
| record_by_id | latency p95 | ms | 0.55 | 0.55 | 0.55 | 1 |
| record_by_id | latency p99 | ms | 0.57 | 0.57 | 0.57 | 1 |
| record_by_id | logical_write_bytes | bytes | 1474885 | 1474885 | 1474885 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2112.786 | 2112.786 | 2112.786 | 1 |
| records_list | cpu_ms | ms | 96760 | 96760 | 96760 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 107.425 | 107.425 | 107.425 | 1 |
| records_list | latency p50 | ms | 96.972 | 96.972 | 96.972 | 1 |
| records_list | latency p95 | ms | 100.25 | 100.25 | 100.25 | 1 |
| records_list | latency p99 | ms | 101.291 | 101.291 | 101.291 | 1 |
| records_list | logical_write_bytes | bytes | 12743643000 | 12743643000 | 12743643000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 10.284 | 10.284 | 10.284 | 1 |
| schedule_add | cpu_ms | ms | 560 | 560 | 560 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 6.673 | 6.673 | 6.673 | 1 |
| schedule_add | latency p50 | ms | 0.957 | 0.957 | 0.957 | 1 |
| schedule_add | latency p95 | ms | 1.29 | 1.29 | 1.29 | 1 |
| schedule_add | latency p99 | ms | 4.927 | 4.927 | 4.927 | 1 |
| schedule_add | logical_write_bytes | bytes | 52478212 | 52478212 | 52478212 | 1 |
| schedule_add | physical_write_bytes | bytes | 66686976 | 66686976 | 66686976 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 927.604 | 927.604 | 927.604 | 1 |
| schedule_delete | cpu_ms | ms | 520 | 520 | 520 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.027 | 5.027 | 5.027 | 1 |
| schedule_delete | latency p50 | ms | 0.864 | 0.864 | 0.864 | 1 |
| schedule_delete | latency p95 | ms | 1.077 | 1.077 | 1.077 | 1 |
| schedule_delete | latency p99 | ms | 1.738 | 1.738 | 1.738 | 1 |
| schedule_delete | logical_write_bytes | bytes | 40333012 | 40333012 | 40333012 | 1 |
| schedule_delete | physical_write_bytes | bytes | 56643584 | 56643584 | 56643584 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1072.96 | 1072.96 | 1072.96 | 1 |
| schedules_list | cpu_ms | ms | 3660 | 3660 | 3660 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 8.163 | 8.163 | 8.163 | 1 |
| schedules_list | latency p50 | ms | 3.859 | 3.859 | 3.859 | 1 |
| schedules_list | latency p95 | ms | 4.427 | 4.427 | 4.427 | 1 |
| schedules_list | latency p99 | ms | 6.844 | 6.844 | 6.844 | 1 |
| schedules_list | logical_write_bytes | bytes | 1286677000 | 1286677000 | 1286677000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 248.698 | 248.698 | 248.698 | 1 |
| startup | data_ready max | ms | 1655.066 | 1655.066 | 1655.066 | 1 |
| startup | data_ready p50 | ms | 1372.374 | 1372.374 | 1372.374 | 1 |
| startup | http_ready max | ms | 246.142 | 246.142 | 246.142 | 1 |
| startup | http_ready p50 | ms | 59.276 | 59.276 | 59.276 | 1 |
| whole_run | cgroup_peak | bytes | 441327616 | 441327616 | 441327616 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 260 | 260 | 260 | 1 |
| whole_run | cpu_ms | ms | 174770 | 174770 | 174770 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 321130496 | 321130496 | 321130496 | 1 |
