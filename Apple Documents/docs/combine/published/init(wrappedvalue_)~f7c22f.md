---
title: "init(wrappedValue:)"
path: /documentation/combine/published/init(wrappedvalue:)
url: https://developer.apple.com/documentation/combine/published/init(wrappedvalue:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(wrappedValue:)

*Initializer*

Creates the published instance with an initial wrapped value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(wrappedValue: Value)
```

## Parameters

- `wrappedValue`: The publisher’s initial value.

## Discussion

Don’t use this initializer directly. Instead, create a property with the `@Published` attribute, as shown here:

```swift
@Published var lastUpdated: Date = Date()
```

## See Also

### Creating a published instance

- [`init(initialValue:)`](init(initialvalue_)~30cbf4.md) — Creates the published instance with an initial value.
