---
title: "subscript(dynamicMember:)"
path: /documentation/swiftui/focusedobject/wrapper/subscript(dynamicmember:)
url: https://developer.apple.com/documentation/swiftui/focusedobject/wrapper/subscript(dynamicmember:)
kind: subscript
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns a binding to the value of a given key path.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency subscript<T>(dynamicMember keyPath: ReferenceWritableKeyPath<ObjectType, T>) -> Binding<T> { get }
```

## Parameters

- `keyPath`: A key path to a specific value on the wrapped object.

## Return Value

A new binding.
