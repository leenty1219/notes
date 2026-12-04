---
title: "attemptRecovery(optionIndex:resultHandler:)"
path: /documentation/foundation/recoverableerror/attemptrecovery(optionindex:resulthandler:)-1zbgz
url: https://developer.apple.com/documentation/foundation/recoverableerror/attemptrecovery(optionindex:resulthandler:)-1zbgz
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attemptRecovery(optionIndex:resultHandler:)

*Instance Method*

Default implementation that uses the application-model recovery mechanism ([`attemptRecovery(optionIndex:)`](attemptrecovery(optionindex_)~51b304.md)) to implement document-modal recovery.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attemptRecovery(optionIndex recoveryOptionIndex: Int, resultHandler handler: @escaping (Bool) -> Void)
```
