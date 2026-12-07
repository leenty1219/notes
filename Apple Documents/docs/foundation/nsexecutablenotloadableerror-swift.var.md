---
title: "NSExecutableNotLoadableError"
path: /documentation/foundation/nsexecutablenotloadableerror-swift.var
url: https://developer.apple.com/documentation/foundation/nsexecutablenotloadableerror-swift.var
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExecutableNotLoadableError

*Global Variable*

The executable type isn’t loadable in the current process.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSExecutableNotLoadableError: Int { get }
```

## See Also

### Errors

- [`NSExecutableErrorMinimum`](nsexecutableerrorminimum-swift.var.md) — The beginning of the range of error codes reserved for errors related to executable files.
- [`NSExecutableArchitectureMismatchError`](nsexecutablearchitecturemismatcherror-swift.var.md) — The executable doesn’t provide an architecture compatible with the current process.
- [`NSExecutableRuntimeMismatchError`](nsexecutableruntimemismatcherror-swift.var.md) — The executable has Objective-C runtime information that’s incompatible with the current process.
- [`NSExecutableLoadError`](nsexecutableloaderror-swift.var.md) — Executable cannot be loaded for an otherwise-unspecified reason.
- [`NSExecutableLinkError`](nsexecutablelinkerror-swift.var.md) — The executable failed due to linking issues.
- [`NSExecutableErrorMaximum`](nsexecutableerrormaximum-swift.var.md) — The end of the range of error codes reserved for errors related to executable files.
