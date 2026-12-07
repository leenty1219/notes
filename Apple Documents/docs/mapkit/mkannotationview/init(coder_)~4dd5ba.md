---
title: "init(coder:)"
path: /documentation/mapkit/mkannotationview/init(coder:)
url: https://developer.apple.com/documentation/mapkit/mkannotationview/init(coder:)
kind: init
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# init(coder:)

*Initializer*

Creates an annotation view using data from the specified unarchiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
init?(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The unarchiver to read data from.

## See Also

### Creating and preparing an annotation view

- [`init(annotation:reuseIdentifier:)`](init(annotation_reuseidentifier_)~ebac97.md) — Creates and returns a new annotation view.
- [`prepareForReuse()`](prepareforreuse().md) — Calls this method when removing the view from the reuse queue.
- [`prepareForDisplay()`](preparefordisplay().md) — Notifies the annotation view that the map view is about to display it.
