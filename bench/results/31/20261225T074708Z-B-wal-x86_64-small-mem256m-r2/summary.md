# B-wal (x86_64-small-mem256m-r2)

- binary: mirakc 4.0.0-dev.0 9a242bfe2ba3a79c8c0586d3bb1b9c0970f8ee63
- started at: 2026-12-25T07:47:09+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2981888 | 2981888 | 2981888 | 1 |
| idle | cgroup_current | bytes | 169185280 | 169185280 | 169185280 | 1 |
| idle | pss | bytes | 114187264 | 114187264 | 114187264 | 1 |
| idle | rss | bytes | 116695040 | 116695040 | 116695040 | 1 |
| program_by_id | cpu_ms | ms | 30 | 30 | 30 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.188 | 0.188 | 0.188 | 1 |
| program_by_id | latency p50 | ms | 0.108 | 0.108 | 0.108 | 1 |
| program_by_id | latency p95 | ms | 0.131 | 0.131 | 0.131 | 1 |
| program_by_id | latency p99 | ms | 0.141 | 0.141 | 0.141 | 1 |
| program_by_id | logical_write_bytes | bytes | 1373914 | 1373914 | 1373914 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 8379.625 | 8379.625 | 8379.625 | 1 |
| programs_all | cpu_ms | ms | 42570 | 42570 | 42570 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 56.321 | 56.321 | 56.321 | 1 |
| programs_all | latency p50 | ms | 42.964 | 42.964 | 42.964 | 1 |
| programs_all | latency p95 | ms | 50.707 | 50.707 | 50.707 | 1 |
| programs_all | latency p99 | ms | 53.18 | 53.18 | 53.18 | 1 |
| programs_all | logical_write_bytes | bytes | 20531874136 | 20531874136 | 20531874136 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 22.976 | 22.976 | 22.976 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 0.816 | 0.816 | 0.816 | 1 |
| programs_by_service | latency p50 | ms | 0.67 | 0.67 | 0.67 | 1 |
| programs_by_service | latency p95 | ms | 0.732 | 0.732 | 0.732 | 1 |
| programs_by_service | latency p99 | ms | 0.767 | 0.767 | 0.767 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310915463 | 310915463 | 310915463 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1451.557 | 1451.557 | 1451.557 | 1 |
| record_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.348 | 0.348 | 0.348 | 1 |
| record_by_id | latency p50 | ms | 0.178 | 0.178 | 0.178 | 1 |
| record_by_id | latency p95 | ms | 0.221 | 0.221 | 0.221 | 1 |
| record_by_id | latency p99 | ms | 0.24 | 0.24 | 0.24 | 1 |
| record_by_id | logical_write_bytes | bytes | 1484577 | 1484577 | 1484577 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 5251.496 | 5251.496 | 5251.496 | 1 |
| records_list | cpu_ms | ms | 820 | 820 | 820 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.263 | 1.263 | 1.263 | 1 |
| records_list | latency p50 | ms | 0.979 | 0.979 | 0.979 | 1 |
| records_list | latency p95 | ms | 1.01 | 1.01 | 1.01 | 1 |
| records_list | latency p99 | ms | 1.032 | 1.032 | 1.032 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 1016.053 | 1016.053 | 1016.053 | 1 |
| schedule_add | cpu_ms | ms | 350 | 350 | 350 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 1.672 | 1.672 | 1.672 | 1 |
| schedule_add | latency p50 | ms | 0.497 | 0.497 | 0.497 | 1 |
| schedule_add | latency p95 | ms | 0.607 | 0.607 | 0.607 | 1 |
| schedule_add | latency p99 | ms | 0.775 | 0.775 | 0.775 | 1 |
| schedule_add | logical_write_bytes | bytes | 46754213 | 46754213 | 46754213 | 1 |
| schedule_add | physical_write_bytes | bytes | 49401856 | 49401856 | 49401856 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1923.423 | 1923.423 | 1923.423 | 1 |
| schedule_delete | cpu_ms | ms | 300 | 300 | 300 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 1.86 | 1.86 | 1.86 | 1 |
| schedule_delete | latency p50 | ms | 0.431 | 0.431 | 0.431 | 1 |
| schedule_delete | latency p95 | ms | 0.547 | 0.547 | 0.547 | 1 |
| schedule_delete | latency p99 | ms | 0.675 | 0.675 | 0.675 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39801212 | 39801212 | 39801212 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44183552 | 44183552 | 44183552 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 2187.92 | 2187.92 | 2187.92 | 1 |
| schedules_list | cpu_ms | ms | 50 | 50 | 50 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.278 | 0.278 | 0.278 | 1 |
| schedules_list | latency p50 | ms | 0.13 | 0.13 | 0.13 | 1 |
| schedules_list | latency p95 | ms | 0.164 | 0.164 | 0.164 | 1 |
| schedules_list | latency p99 | ms | 0.189 | 0.189 | 0.189 | 1 |
| schedules_list | logical_write_bytes | bytes | 11131000 | 11131000 | 11131000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 6977.878 | 6977.878 | 6977.878 | 1 |
| startup | data_ready max | ms | 410.951 | 410.951 | 410.951 | 1 |
| startup | data_ready p50 | ms | 399.162 | 399.162 | 399.162 | 1 |
| startup | http_ready max | ms | 68.685 | 68.685 | 68.685 | 1 |
| startup | http_ready p50 | ms | 57.836 | 57.836 | 57.836 | 1 |
| whole_run | cgroup_peak | bytes | 257806336 | 257806336 | 257806336 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 190 | 190 | 190 | 1 |
| whole_run | cpu_ms | ms | 49720 | 49720 | 49720 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 199712768 | 199712768 | 199712768 | 1 |
