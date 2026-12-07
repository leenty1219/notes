---
title: "prepareForDisplay()"
path: /documentation/mapkit/mkannotationview/preparefordisplay()
url: https://developer.apple.com/documentation/mapkit/mkannotationview/preparefordisplay()
kind: method
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# prepareForDisplay()

*Instance Method*

Notifies the annotation view that the map view is about to display it.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func prepareForDisplay()
```

## Discussion

Use this method to prepare the content of your annotation view.

## See Also

### Creating and preparing an annotation view

- [`init(annotation:reuseIdentifier:)`](init(annotation_reuseidentifier_)~ebac97.md) — Creates and returns a new annotation view.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an annotation view using data from the specified unarchiver.
- [`prepareForReuse()`](prepareforreuse().md) — Calls this method when removing the view from the reuse queue.
