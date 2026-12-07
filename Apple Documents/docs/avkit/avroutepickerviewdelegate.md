---
title: "AVRoutePickerViewDelegate"
path: /documentation/avkit/avroutepickerviewdelegate
url: https://developer.apple.com/documentation/avkit/avroutepickerviewdelegate
kind: protocol
module: AVKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 11.0+"
---

# AVRoutePickerViewDelegate

*Protocol*

A protocol that defines the methods to adopt to respond to route picker view presentation events.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 11.0+

```swift
protocol AVRoutePickerViewDelegate : NSObjectProtocol
```

## Topics

### Presenting routes

- [`routePickerViewWillBeginPresentingRoutes(_:)`](avroutepickerviewdelegate/routepickerviewwillbeginpresentingroutes(__)~2b94b7.md) — Tells the delegate that the route picker view is about to begin presenting routes to the user.
- [`routePickerViewDidEndPresentingRoutes(_:)`](avroutepickerviewdelegate/routepickerviewdidendpresentingroutes(__)~7fd712.md) — Tells the delegate when the route picker view finishes presenting routes to the user.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Route selection

- [`AVRoutePickerView`](avroutepickerview.md) — A view that presents a list of nearby media receivers.
- [`AVRoutePickerViewButtonStyle`](avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
