---
title: "register(_:forAnnotationViewWithReuseIdentifier:)"
path: /documentation/mapkit/mkmapview/register(_:forannotationviewwithreuseidentifier:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/register(_:forannotationviewwithreuseidentifier:)
kind: method
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# register(_:forAnnotationViewWithReuseIdentifier:)

*Instance Method*

Registers an annotation view class that the map can create automatically.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func register(_ viewClass: AnyClass?, forAnnotationViewWithReuseIdentifier identifier: String)
```

## Parameters

- `viewClass`: The class of an annotation view that you use in your map. The class needs to be a subclass of [`MKAnnotationView`](../mkannotationview.md).
- `identifier`: The reuse identifier to associate with the specified class. This parameter can’t be `nil` or an empty string.

## Discussion

Use this method to register one or more views that you use to display annotations on your map. Register your classes before adding any annotations to the map.

When you register an annotation view class using this method, the [`dequeueReusableAnnotationView(withIdentifier:for:)`](dequeuereusableannotationview(withidentifier_for_)~ab4e45.md) method uses the provided identifier to create the view that you register. It creates a new view only if an existing view isn’t available for reuse.

## See Also

### Creating annotation views

- [`dequeueReusableAnnotationView(withIdentifier:for:)`](dequeuereusableannotationview(withidentifier_for_)~ab4e45.md) — Returns a reusable annotation view using the specified identifier with a specified existing annotation view, if possible.
- [`dequeueReusableAnnotationView(withIdentifier:)`](dequeuereusableannotationview(withidentifier_)~49fb2e.md) — Returns a reusable annotation view using its identifier.
- [`view(for:)`](view(for_)-33w8k~34291c.md) — Returns the annotation view associated with the specified annotation object, if any.
- [`MKMapViewDefaultAnnotationViewReuseIdentifier`](../mkmapviewdefaultannotationviewreuseidentifier.md) — The default reuse identifier for your map’s annotation views.
- [`MKMapViewDefaultClusterAnnotationViewReuseIdentifier`](../mkmapviewdefaultclusterannotationviewreuseidentifier.md) — The default reuse identifier for the annotation view representing a cluster of annotations.
