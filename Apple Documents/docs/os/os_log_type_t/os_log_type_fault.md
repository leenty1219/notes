---
title: "OS_LOG_TYPE_FAULT"
path: /documentation/os/os_log_type_t/os_log_type_fault
url: https://developer.apple.com/documentation/os/os_log_type_t/os_log_type_fault
kind: case
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_LOG_TYPE_FAULT

*Enumeration Case*

The fault log level.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
OS_LOG_TYPE_FAULT
```

## Discussion

Logging a message at this level is equivalent to calling the [`os_log_fault`](../os_log_fault.md) function. Use this level only to capture system-level or multi-process information when reporting system errors.

Fault-level messages are always saved in the data store. They remain there until a storage quota is exceeded, at which point, the oldest messages are purged. If an activity object exists, logging at this level captures information for the entire process chain.
