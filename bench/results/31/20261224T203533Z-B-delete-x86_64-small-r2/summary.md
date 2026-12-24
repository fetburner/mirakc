# B-delete (x86_64-small-r2)

- binary: mirakc 4.0.0-dev.0 5c34a79ca3655d28632b1f85533c11564c49e3c3
- started at: 2026-12-24T20:35:33+00:00
- memory limit: none

Median of the runs, with the smallest and the largest run.

| scenario | metric | unit | median | min | max | runs |
|----------|--------|------|--------|-----|-----|------|
| files | cache/clocks.json | bytes | 3365 | 3365 | 3365 | 1 |
| files | cache/schedules.json | bytes | 23918562 | 23918562 | 23918562 | 1 |
| files | cache/services.json | bytes | 15257 | 15257 | 15257 | 1 |
| files | recording/mirakc.sqlite3 | bytes | 2969600 | 2969600 | 2969600 | 1 |
| idle | cgroup_current | bytes | 165568512 | 165568512 | 165568512 | 1 |
| idle | pss | bytes | 110259200 | 110259200 | 110259200 | 1 |
| idle | rss | bytes | 112701440 | 112701440 | 112701440 | 1 |
| program_by_id | cpu_ms | ms | 80 | 80 | 80 | 1 |
| program_by_id | failures | requests | 0 | 0 | 0 | 1 |
| program_by_id | latency max | ms | 0.361 | 0.361 | 0.361 | 1 |
| program_by_id | latency p50 | ms | 0.253 | 0.253 | 0.253 | 1 |
| program_by_id | latency p95 | ms | 0.289 | 0.289 | 0.289 | 1 |
| program_by_id | latency p99 | ms | 0.307 | 0.307 | 0.307 | 1 |
| program_by_id | logical_write_bytes | bytes | 1389531 | 1389531 | 1389531 | 1 |
| program_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| program_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| program_by_id | throughput | requests/s | 3594.305 | 3594.305 | 3594.305 | 1 |
| programs_all | cpu_ms | ms | 62150 | 62150 | 62150 | 1 |
| programs_all | failures | requests | 0 | 0 | 0 | 1 |
| programs_all | latency max | ms | 83.87 | 83.87 | 83.87 | 1 |
| programs_all | latency p50 | ms | 61.558 | 61.558 | 61.558 | 1 |
| programs_all | latency p95 | ms | 65.142 | 65.142 | 65.142 | 1 |
| programs_all | latency p99 | ms | 69.038 | 69.038 | 69.038 | 1 |
| programs_all | logical_write_bytes | bytes | 20531824944 | 20531824944 | 20531824944 | 1 |
| programs_all | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_all | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_all | throughput | requests/s | 16.12 | 16.12 | 16.12 | 1 |
| programs_by_service | cpu_ms | ms | 820 | 820 | 820 | 1 |
| programs_by_service | failures | requests | 0 | 0 | 0 | 1 |
| programs_by_service | latency max | ms | 1.399 | 1.399 | 1.399 | 1 |
| programs_by_service | latency p50 | ms | 1.037 | 1.037 | 1.037 | 1 |
| programs_by_service | latency p95 | ms | 1.159 | 1.159 | 1.159 | 1 |
| programs_by_service | latency p99 | ms | 1.232 | 1.232 | 1.232 | 1 |
| programs_by_service | logical_write_bytes | bytes | 310847992 | 310847992 | 310847992 | 1 |
| programs_by_service | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| programs_by_service | requests | requests | 1000 | 1000 | 1000 | 1 |
| programs_by_service | throughput | requests/s | 943.356 | 943.356 | 943.356 | 1 |
| record_by_id | cpu_ms | ms | 230 | 230 | 230 | 1 |
| record_by_id | failures | requests | 0 | 0 | 0 | 1 |
| record_by_id | latency max | ms | 0.496 | 0.496 | 0.496 | 1 |
| record_by_id | latency p50 | ms | 0.381 | 0.381 | 0.381 | 1 |
| record_by_id | latency p95 | ms | 0.424 | 0.424 | 0.424 | 1 |
| record_by_id | latency p99 | ms | 0.446 | 0.446 | 0.446 | 1 |
| record_by_id | logical_write_bytes | bytes | 1480310 | 1480310 | 1480310 | 1 |
| record_by_id | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| record_by_id | requests | requests | 1000 | 1000 | 1000 | 1 |
| record_by_id | throughput | requests/s | 2473.3 | 2473.3 | 2473.3 | 1 |
| records_list | cpu_ms | ms | 1460 | 1460 | 1460 | 1 |
| records_list | failures | requests | 0 | 0 | 0 | 1 |
| records_list | latency max | ms | 2.161 | 2.161 | 2.161 | 1 |
| records_list | latency p50 | ms | 1.623 | 1.623 | 1.623 | 1 |
| records_list | latency p95 | ms | 1.688 | 1.688 | 1.688 | 1 |
| records_list | latency p99 | ms | 1.746 | 1.746 | 1.746 | 1 |
| records_list | logical_write_bytes | bytes | 127954000 | 127954000 | 127954000 | 1 |
| records_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| records_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| records_list | throughput | requests/s | 606.677 | 606.677 | 606.677 | 1 |
| schedule_add | cpu_ms | ms | 770 | 770 | 770 | 1 |
| schedule_add | failures | requests | 0 | 0 | 0 | 1 |
| schedule_add | latency max | ms | 8.464 | 8.464 | 8.464 | 1 |
| schedule_add | latency p50 | ms | 1.673 | 1.673 | 1.673 | 1 |
| schedule_add | latency p95 | ms | 2.204 | 2.204 | 2.204 | 1 |
| schedule_add | latency p99 | ms | 4.661 | 4.661 | 4.661 | 1 |
| schedule_add | logical_write_bytes | bytes | 76198139 | 76198139 | 76198139 | 1 |
| schedule_add | physical_write_bytes | bytes | 84983808 | 84983808 | 84983808 | 1 |
| schedule_add | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedule_add | throughput | requests/s | 556.888 | 556.888 | 556.888 | 1 |
| schedule_delete | cpu_ms | ms | 740 | 740 | 740 | 1 |
| schedule_delete | failures | requests | 0 | 0 | 0 | 1 |
| schedule_delete | latency max | ms | 5.597 | 5.597 | 5.597 | 1 |
| schedule_delete | latency p50 | ms | 1.511 | 1.511 | 1.511 | 1 |
| schedule_delete | latency p95 | ms | 1.876 | 1.876 | 1.876 | 1 |
| schedule_delete | latency p99 | ms | 4.244 | 4.244 | 4.244 | 1 |
| schedule_delete | logical_write_bytes | bytes | 70924980 | 70924980 | 70924980 | 1 |
| schedule_delete | physical_write_bytes | bytes | 81428480 | 81428480 | 81428480 | 1 |
| schedule_delete | requests | requests | 1100 | 1100 | 1100 | 1 |
| schedule_delete | throughput | requests/s | 622.606 | 622.606 | 622.606 | 1 |
| schedules_list | cpu_ms | ms | 150 | 150 | 150 | 1 |
| schedules_list | failures | requests | 0 | 0 | 0 | 1 |
| schedules_list | latency max | ms | 0.453 | 0.453 | 0.453 | 1 |
| schedules_list | latency p50 | ms | 0.301 | 0.301 | 0.301 | 1 |
| schedules_list | latency p95 | ms | 0.369 | 0.369 | 0.369 | 1 |
| schedules_list | latency p99 | ms | 0.387 | 0.387 | 0.387 | 1 |
| schedules_list | logical_write_bytes | bytes | 12426000 | 12426000 | 12426000 | 1 |
| schedules_list | physical_write_bytes | bytes | 0 | 0 | 0 | 1 |
| schedules_list | requests | requests | 1000 | 1000 | 1000 | 1 |
| schedules_list | throughput | requests/s | 3009.802 | 3009.802 | 3009.802 | 1 |
| startup | data_ready max | ms | 703.174 | 703.174 | 703.174 | 1 |
| startup | data_ready p50 | ms | 669.354 | 669.354 | 669.354 | 1 |
| startup | http_ready max | ms | 115.272 | 115.272 | 115.272 | 1 |
| startup | http_ready p50 | ms | 86.587 | 86.587 | 86.587 | 1 |
| whole_run | cgroup_peak | bytes | 284291072 | 284291072 | 284291072 | 1 |
| whole_run | clean_shutdown | bool | 1 | 1 | 1 | 1 |
| whole_run | cpu_children_ms | ms | 320 | 320 | 320 | 1 |
| whole_run | cpu_ms | ms | 73790 | 73790 | 73790 | 1 |
| whole_run | oom_kills | count | 0 | 0 | 0 | 1 |
| whole_run | peak_rss | bytes | 226164736 | 226164736 | 226164736 | 1 |
