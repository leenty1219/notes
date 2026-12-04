---
title: "setSelected(_:animated:)"
path: /documentation/mapkit/mkannotationview/setselected(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkannotationview/setselected(_:animated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# setSelected(_:animated:)

*Instance Method*

Sets the selection state of the annotation view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func setSelected(_ selected: Bool, animated: Bool)
```

## Parameters

- `selected`: Contains the value [`true`](../../swift/true.md) if the view displays in a selected state.
- `animated`: Set to [`true`](../../swift/true.md) if the map view animates the change in selection state.

## Discussion

Dont call this method directly. An [`MKMapView`](../mkmapview.md) object calls this method in response to user interactions with the annotation.

## See Also

### Related Documentation

- [`selectAnnotation(_:animated:)`](../mkmapview/selectannotation(__animated_)~e93cb1.md) — Selects the specified annotation and displays a callout view for it.

### Managing the selection state

- [`isSelected`](isselected.md) — A Boolean value that indicates whether the annotation view is in a selected state.
