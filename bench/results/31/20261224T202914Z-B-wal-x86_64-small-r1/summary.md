# B-wal (x86_64-small-r1)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:29:14+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2932736 | 2932736 | 2932736 | 1 |
| idle | cgroup_current | bytes | 174903296 | 174903296 | 174903296 | 1 |
| idle | pss | bytes | 119493632 | 119493632 | 119493632 | 1 |
| idle | rss | bytes | 122015744 | 122015744 | 122015744 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.232 | 0.232 | 0.232 | 1 |
| program_by_id | latency p50 | ms | 0.168 | 0.168 | 0.168 | 1 |
| program_by_id | latency p95 | ms | 0.193 | 0.193 | 0.193 | 1 |
| program_by_id | latency p99 | ms | 0.205 | 0.205 | 0.205 | 1 |
| program_by_id | logical_write_bytes | bytes | 1393408 | 1393408 | 1393408 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 5644.187 | 5644.187 | 5644.187 | 1 |
| programs_all | cpu_ms | ms | 52280 | 52280 | 52280 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 78.597 | 78.597 | 78.597 | 1 |
| programs_all | latency p50 | ms | 47.442 | 47.442 | 47.442 | 1 |
| programs_all | latency p95 | ms | 64.473 | 64.473 | 64.473 | 1 |
| programs_all | latency p99 | ms | 67.562 | 67.562 | 67.562 | 1 |
| programs_all | logical_write_bytes | bytes | 20531725232 | 20531725232 | 20531725232 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 19.692 | 19.692 | 19.692 | 1 |
| programs_by_service | cpu_ms | ms | 520 | 520 | 520 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 2.257 | 2.257 | 2.257 | 1 |
| programs_by_service | latency p50 | ms | 0.634 | 0.634 | 0.634 | 1 |
| programs_by_service | latency p95 | ms | 0.715 | 0.715 | 0.715 | 1 |
| programs_by_service | latency p99 | ms | 0.782 | 0.782 | 0.782 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310853652 | 310853652 | 310853652 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 1545.507 | 1545.507 | 1545.507 | 1 |
| record_by_id | cpu_ms | ms | 120 | 120 | 120 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.393 | 0.393 | 0.393 | 1 |
| record_by_id | latency p50 | ms | 0.219 | 0.219 | 0.219 | 1 |
| record_by_id | latency p95 | ms | 0.268 | 0.268 | 0.268 | 1 |
| record_by_id | latency p99 | ms | 0.288 | 0.288 | 0.288 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480410 | 1480410 | 1480410 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 4298.373 | 4298.373 | 4298.373 | 1 |
| records_list | cpu_ms | ms | 1010 | 1010 | 1010 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 1.368 | 1.368 | 1.368 | 1 |
| records_list | latency p50 | ms | 1.124 | 1.124 | 1.124 | 1 |
| records_list | latency p95 | ms | 1.174 | 1.174 | 1.174 | 1 |
| records_list | latency p99 | ms | 1.203 | 1.203 | 1.203 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 876.208 | 876.208 | 876.208 | 1 |
| schedule_add | cpu_ms | ms | 320 | 320 | 320 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 5.917 | 5.917 | 5.917 | 1 |
| schedule_add | latency p50 | ms | 0.578 | 0.578 | 0.578 | 1 |
| schedule_add | latency p95 | ms | 0.709 | 0.709 | 0.709 | 1 |
| schedule_add | latency p99 | ms | 1.112 | 1.112 | 1.112 | 1 |
| schedule_add | logical_write_bytes | bytes | 46640561 | 46640561 | 46640561 | 1 |
| schedule_add | physical_write_bytes | bytes | 49364992 | 49364992 | 49364992 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 1627.976 | 1627.976 | 1627.976 | 1 |
| schedule_delete | cpu_ms | ms | 270 | 270 | 270 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.074 | 5.074 | 5.074 | 1 |
| schedule_delete | latency p50 | ms | 0.519 | 0.519 | 0.519 | 1 |
| schedule_delete | latency p95 | ms | 0.64 | 0.64 | 0.64 | 1 |
| schedule_delete | latency p99 | ms | 0.815 | 0.815 | 0.815 | 1 |
| schedule_delete | logical_write_bytes | bytes | 39834780 | 39834780 | 39834780 | 1 |
| schedule_delete | physical_write_bytes | bytes | 44191744 | 44191744 | 44191744 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 1828.105 | 1828.105 | 1828.105 | 1 |
| schedules_list | cpu_ms | ms | 90 | 90 | 90 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.329 | 0.329 | 0.329 | 1 |
| schedules_list | latency p50 | ms | 0.194 | 0.194 | 0.194 | 1 |
| schedules_list | latency p95 | ms | 0.222 | 0.222 | 0.222 | 1 |
| schedules_list | latency p99 | ms | 0.244 | 0.244 | 0.244 | 1 |
| schedules_list | logical_write_bytes | bytes | 15745000 | 15745000 | 15745000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 5017.975 | 5017.975 | 5017.975 | 1 |
| startup | data_ready max | ms | 468.2 | 468.2 | 468.2 | 1 |
| startup | data_ready p50 | ms | 446.463 | 446.463 | 446.463 | 1 |
| startup | http_ready max | ms | 63.825 | 63.825 | 63.825 | 1 |
| startup | http_ready p50 | ms | 58.809 | 58.809 | 58.809 | 1 |
| whole_run | cgroup_peak | bytes | 273137664 | 273137664 | 273137664 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 240 | 240 | 240 | 1 |
| whole_run | cpu_ms | ms | 60830 | 60830 | 60830 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 215220224 | 215220224 | 215220224 | 1 |
