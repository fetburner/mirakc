# B-wal (x86_64-small-mem256m-r5)

- binary: mirakc 4.0.0-dev.0 2a896fe0b0f890145b72a401a681991a78a2334d
- started at: 2026-12-24T15:16:35+00:00
- memory limit: 268435456

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2940928 | 2940928 | 2940928 | 1 |
| idle | cgroup_current | bytes | 175415296 | 175415296 | 175415296 | 1 |
| idle | pss | bytes | 119566336 | 119566336 | 119566336 | 1 |
| idle | rss | bytes | 121929728 | 121929728 | 121929728 | 1 |
| program_by_id | cpu_ms | ms | 110 | 110 | 110 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 2.343 | 2.343 | 2.343 | 1 |
| program_by_id | latency p50 | ms | 0.264 | 0.264 | 0.264 | 1 |
| program_by_id | latency p95 | ms | 0.328 | 0.328 | 0.328 | 1 |
| program_by_id | latency p99 | ms | 0.342 | 0.342 | 0.342 | 1 |
| program_by_id | logical_write_bytes | bytes | 1386649 | 1386649 | 1386649 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3381.536 | 3381.536 | 3381.536 | 1 |
| programs_all | cpu_ms | ms | 63100 | 63100 | 63100 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 76.456 | 76.456 | 76.456 | 1 |
| programs_all | latency p50 | ms | 62.348 | 62.348 | 62.348 | 1 |
| programs_all | latency p95 | ms | 68.402 | 68.402 | 68.402 | 1 |
| programs_all | latency p99 | ms | 72.092 | 72.092 | 72.092 | 1 |
| programs_all | logical_write_bytes | bytes | 20531805992 | 20531805992 | 20531805992 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 15.922 | 15.922 | 15.922 | 1 |
| programs_by_service | cpu_ms | ms | 850 | 850 | 850 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.89 | 1.89 | 1.89 | 1 |
| programs_by_service | latency p50 | ms | 1.056 | 1.056 | 1.056 | 1 |
| programs_by_service | latency p95 | ms | 1.179 | 1.179 | 1.179 | 1 |
| programs_by_service | latency p99 | ms | 1.311 | 1.311 | 1.311 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310958874 | 310958874 | 310958874 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 921.552 | 921.552 | 921.552 | 1 |
| record_by_id | cpu_ms | ms | 210 | 210 | 210 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.918 | 0.918 | 0.918 | 1 |
| record_by_id | latency p50 | ms | 0.38 | 0.38 | 0.38 | 1 |
| record_by_id | latency p95 | ms | 0.423 | 0.423 | 0.423 | 1 |
| record_by_id | latency p99 | ms | 0.445 | 0.445 | 0.445 | 1 |
| record_by_id | logical_write_bytes | bytes | 1477189 | 1477189 | 1477189 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2486.329 | 2486.329 | 2486.329 | 1 |
| records_list | cpu_ms | ms | 1440 | 1440 | 1440 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.99 | 2.99 | 2.99 | 1 |
| records_list | latency p50 | ms | 1.577 | 1.577 | 1.577 | 1 |
| records_list | latency p95 | ms | 1.712 | 1.712 | 1.712 | 1 |
| records_list | latency p99 | ms | 1.829 | 1.829 | 1.829 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 617.109 | 617.109 | 617.109 | 1 |
| schedule_add | cpu_ms | ms | 450 | 450 | 450 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 4.827 | 4.827 | 4.827 | 1 |
| schedule_add | latency p50 | ms | 0.797 | 0.797 | 0.797 | 1 |
| schedule_add | latency p95 | ms | 0.969 | 0.969 | 0.969 | 1 |
| schedule_add | latency p99 | ms | 2.653 | 2.653 | 2.653 | 1 |
| schedule_add | logical_write_bytes | bytes | 46883884 | 46883884 | 46883884 | 1 |
| schedule_add | physical_write_bytes | bytes | 49422336 | 49422336 | 49422336 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1170.409 | 1170.409 | 1170.409 | 1 |
| schedule_delete | cpu_ms | ms | 420 | 420 | 420 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 6.065 | 6.065 | 6.065 | 1 |
| schedule_delete | latency p50 | ms | 0.679 | 0.679 | 0.679 | 1 |
| schedule_delete | latency p95 | ms | 0.803 | 0.803 | 0.803 | 1 |
| schedule_delete | latency p99 | ms | 2.186 | 2.186 | 2.186 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39765340 | 39765340 | 39765340 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44077056 | 44077056 | 44077056 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1394.86 | 1394.86 | 1394.86 | 1 |
| schedules_list | cpu_ms | ms | 170 | 170 | 170 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.412 | 0.412 | 0.412 | 1 |
| schedules_list | latency p50 | ms | 0.343 | 0.343 | 0.343 | 1 |
| schedules_list | latency p95 | ms | 0.374 | 0.374 | 0.374 | 1 |
| schedules_list | latency p99 | ms | 0.387 | 0.387 | 0.387 | 1 |
| schedules_list | logical_write_bytes | bytes | 14034000 | 14034000 | 14034000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 2743.864 | 2743.864 | 2743.864 | 1 |
| startup | data_ready max | ms | 653.838 | 653.838 | 653.838 | 1 |
| startup | data_ready p50 | ms | 633.516 | 633.516 | 633.516 | 1 |
| startup | http_ready max | ms | 65.947 | 65.947 | 65.947 | 1 |
| startup | http_ready p50 | ms | 63.482 | 63.482 | 63.482 | 1 |
| whole_run | cgroup_peak | bytes | 268435456 | 268435456 | 268435456 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 74110 | 74110 | 74110 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 223010816 | 223010816 | 223010816 | 1 |
