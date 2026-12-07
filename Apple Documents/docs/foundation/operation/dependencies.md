---
title: "dependencies"
path: /documentation/foundation/operation/dependencies
url: https://developer.apple.com/documentation/foundation/operation/dependencies
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dependencies

*Instance Property*

An array of the operation objects that must finish executing before the current object can begin executing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dependencies: [Operation] { get }
```

## Discussion

This property contains an array of `NSOperation` objects. To add an object to this array, use the [`addDependency(_:)`](adddependency(__)~e5dd04.md) method.

An operation object must not execute until all of its dependent operations finish executing. Operations are not removed from this dependency list as they finish executing. You can use this list to track all dependent operations, including those that have already finished executing. The only way to remove an operation from this list is to use the [`removeDependency(_:)`](removedependency(__)~433d38.md) method.

## See Also

### Managing Dependencies

- [`addDependency(_:)`](adddependency(__)~e5dd04.md) — Makes the receiver dependent on the completion of the specified operation.
- [`removeDependency(_:)`](removedependency(__)~433d38.md) — Removes the receiver’s dependence on the specified operation.
