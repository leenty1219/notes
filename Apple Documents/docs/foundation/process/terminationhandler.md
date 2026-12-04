---
title: "terminationHandler"
path: /documentation/foundation/process/terminationhandler
url: https://developer.apple.com/documentation/foundation/process/terminationhandler
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# terminationHandler

*Instance Property*

A completion block the system invokes when the task completes.

**Availability:** macOS 10.7+

```swift
var terminationHandler: (@Sendable (Process) -> Void)? { get set }
```

## Discussion

The system passes the task object to the block to allow access to the task parameters, for example to determine if the task completed successfully.

This block isn’t guaranteed to be fully executed prior to [`waitUntilExit()`](waituntilexit().md) returning.
