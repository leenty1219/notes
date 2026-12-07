---
title: "prepareForReuse()"
path: /documentation/mapkit/mkannotationview/prepareforreuse()
url: https://developer.apple.com/documentation/mapkit/mkannotationview/prepareforreuse()
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# prepareForReuse()

*Instance Method*

Calls this method when removing the view from the reuse queue.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func prepareForReuse()
```

## Discussion

The default implementation of this method does nothing. You can override it in your custom annotation views and use it to put the view in a known state before the map view returns it to your map view delegate.

## See Also

### Related Documentation

- [`dequeueReusableAnnotationView(withIdentifier:)`](../mkmapview/dequeuereusableannotationview(withidentifier_)~49fb2e.md) — Returns a reusable annotation view using its identifier.

### Creating and preparing an annotation view

- [`init(annotation:reuseIdentifier:)`](init(annotation_reuseidentifier_)~ebac97.md) — Creates and returns a new annotation view.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates an annotation view using data from the specified unarchiver.
- [`prepareForDisplay()`](preparefordisplay().md) — Notifies the annotation view that the map view is about to display it.
