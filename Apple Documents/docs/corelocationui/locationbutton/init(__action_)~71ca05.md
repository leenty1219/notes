---
title: "init(_:action:)"
path: /documentation/corelocationui/locationbutton/init(_:action:)
url: https://developer.apple.com/documentation/corelocationui/locationbutton/init(_:action:)
kind: init
module: CoreLocationUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+"
---

# init(_:action:)

*Initializer*

Creates a location button with the specified title and action.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, watchOS 8.0+

```swift
nonisolated init(_ title: LocationButton.Title? = .currentLocation, action: @escaping () -> Void)
```

## Parameters

- `title`: The text that the button displays. For possible values, see [`LocationButton.Title`](title.md).
- `action`: The action that initiates every time the user taps the button.

## See Also

### Creating a location button

- [`LocationButton.Title`](title.md) — Constants that specify the text of a button title.
