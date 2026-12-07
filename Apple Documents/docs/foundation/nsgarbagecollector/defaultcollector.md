---
title: "defaultCollector"
path: /documentation/foundation/nsgarbagecollector/defaultcollector
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/defaultcollector
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# defaultCollector

*Type Method*

Returns the default garbage collector.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
+ (id) defaultCollector;
```

## Return Value

The default garbage collector for the current process. Returns `nil` if the current process is not running with garbage collection.

## Discussion

There is at most one garbage collector for Cocoa within a single process.
