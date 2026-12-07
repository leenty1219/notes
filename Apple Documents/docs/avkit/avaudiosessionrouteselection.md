---
title: "AVAudioSessionRouteSelection"
path: /documentation/avkit/avaudiosessionrouteselection
url: https://developer.apple.com/documentation/avkit/avaudiosessionrouteselection
kind: enum
module: AVKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# AVAudioSessionRouteSelection

*Enumeration*

Constants that indicate the audio route selection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, visionOS 1.0+

```occ
enum AVAudioSessionRouteSelection : NSInteger;
```

## Topics

### Creating a route selection

- [`AVAudioSessionRouteSelectionNone`](avaudiosessionrouteselection/avaudiosessionrouteselectionnone.md) — No route selection.
- [`AVAudioSessionRouteSelectionLocal`](avaudiosessionrouteselection/avaudiosessionrouteselectionlocal.md) — A local device selection.
- [`AVAudioSessionRouteSelectionExternal`](avaudiosessionrouteselection/avaudiosessionrouteselectionexternal.md) — An external device selection.

## See Also

### Route selection

- [`AVRoutePickerView`](avroutepickerview.md) — A view that presents a list of nearby media receivers.
- [`AVRoutePickerViewDelegate`](avroutepickerviewdelegate.md) — A protocol that defines the methods to adopt to respond to route picker view presentation events.
- [`AVRoutePickerViewButtonStyle`](avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
