---
title: "subscript(dynamicMember:)"
path: /documentation/swiftui/environmentobject/wrapper/subscript(dynamicmember:)
url: https://developer.apple.com/documentation/swiftui/environmentobject/wrapper/subscript(dynamicmember:)
kind: subscript
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Returns a binding to the resulting value of a given key path.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency subscript<Subject>(dynamicMember keyPath: ReferenceWritableKeyPath<ObjectType, Subject>) -> Binding<Subject> { get }
```

## Parameters

- `keyPath`: A key path to a specific resulting value.

## Return Value

A new binding.
