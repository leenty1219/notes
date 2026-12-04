---
title: "removeDependency(_:)"
path: /documentation/foundation/operation/removedependency(_:)
url: https://developer.apple.com/documentation/foundation/operation/removedependency(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeDependency(_:)

*Instance Method*

Removes the receiver’s dependence on the specified operation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeDependency(_ op: Operation)
```

## Parameters

- `op`: The dependent operation to be removed from the receiver.

## Discussion

This method may change the `isReady` and `dependencies` properties of the receiver.

## See Also

### Managing Dependencies

- [`addDependency(_:)`](adddependency(__)~e5dd04.md) — Makes the receiver dependent on the completion of the specified operation.
- [`dependencies`](dependencies.md) — An array of the operation objects that must finish executing before the current object can begin executing.
