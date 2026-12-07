---
title: "attemptRecovery(optionIndex:resultHandler:)"
path: /documentation/foundation/recoverableerror/attemptrecovery(optionindex:resulthandler:)
url: https://developer.apple.com/documentation/foundation/recoverableerror/attemptrecovery(optionindex:resulthandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attemptRecovery(optionIndex:resultHandler:)

*Instance Method*

Attempt to recover from this error when the user selected the option at the given index. This routine must call handler and indicate whether recovery was successful (or not).

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attemptRecovery(optionIndex recoveryOptionIndex: Int, resultHandler handler: @escaping (Bool) -> Void)
```

## Discussion

This entry point is used for recovery of errors handled at a “document” granularity, that do not affect the entire application.

## Default Implementations

### RecoverableError Implementations

- [`attemptRecovery(optionIndex:resultHandler:)`](attemptrecovery(optionindex_resulthandler_)-1zbgz~a4eec8.md) — Default implementation that uses the application-model recovery mechanism ([`attemptRecovery(optionIndex:)`](attemptrecovery(optionindex_)~51b304.md)) to implement document-modal recovery.
