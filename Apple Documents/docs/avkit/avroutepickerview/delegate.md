---
title: "delegate"
path: /documentation/avkit/avroutepickerview/delegate
url: https://developer.apple.com/documentation/avkit/avroutepickerview/delegate
kind: property
module: AVKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 11.0+"
---

# delegate

*Instance Property*

The delegate object for the route picker.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 11.0+

```swift
weak var delegate: (any AVRoutePickerViewDelegate)? { get set }
```

## See Also

### Configuring the delegate

- [`AVRoutePickerViewDelegate`](../avroutepickerviewdelegate.md) — A protocol that defines the methods to adopt to respond to route picker view presentation events.
