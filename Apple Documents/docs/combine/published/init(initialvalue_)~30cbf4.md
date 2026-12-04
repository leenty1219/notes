---
title: "init(initialValue:)"
path: /documentation/combine/published/init(initialvalue:)
url: https://developer.apple.com/documentation/combine/published/init(initialvalue:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(initialValue:)

*Initializer*

Creates the published instance with an initial value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(initialValue: Value)
```

## Parameters

- `initialValue`: The publisher’s initial value.

## Discussion

Don’t use this initializer directly. Instead, create a property with the `@Published` attribute, as shown here:

```swift
@Published var lastUpdated: Date = Date()
```

## See Also

### Creating a published instance

- [`init(wrappedValue:)`](init(wrappedvalue_)~f7c22f.md) — Creates the published instance with an initial wrapped value.
