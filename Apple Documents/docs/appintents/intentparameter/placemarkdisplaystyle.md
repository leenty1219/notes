---
title: "IntentParameter.PlacemarkDisplayStyle"
path: /documentation/appintents/intentparameter/placemarkdisplaystyle
url: https://developer.apple.com/documentation/appintents/intentparameter/placemarkdisplaystyle
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentParameter.PlacemarkDisplayStyle

*Enumeration*

Describes a location’s display style in Shortcuts and Siri Suggestions.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum PlacemarkDisplayStyle
```

## Topics

### Getting the display styles

- [`IntentParameter.PlacemarkDisplayStyle.name`](placemarkdisplaystyle/name.md) — A display style that shows only the location’s city.
- [`IntentParameter.PlacemarkDisplayStyle.address`](placemarkdisplaystyle/address.md) — A display style that shows the location’s full address.
- [`IntentParameter.PlacemarkDisplayStyle.city`](placemarkdisplaystyle/city.md) — A display style that shows only the location’s city.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Accessing the display style

- [`displayStyle`](displaystyle.md)
