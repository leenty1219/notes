---
title: "MKMapViewDefaultAnnotationViewReuseIdentifier"
path: /documentation/mapkit/mkmapviewdefaultannotationviewreuseidentifier
url: https://developer.apple.com/documentation/mapkit/mkmapviewdefaultannotationviewreuseidentifier
kind: var
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# MKMapViewDefaultAnnotationViewReuseIdentifier

*Global Variable*

The default reuse identifier for your map’s annotation views.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
let MKMapViewDefaultAnnotationViewReuseIdentifier: String
```

## Discussion

Use this constant to register a default annotation view. This map view uses this default annotation view when your map view’s delegate doesn’t implement the [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-8humz~3197c9.md) method, or when that method returns `nil`.

## See Also

### Creating annotation views

- [`register(_:forAnnotationViewWithReuseIdentifier:)`](mkmapview/register(__forannotationviewwithreuseidentifier_)~241781.md) — Registers an annotation view class that the map can create automatically.
- [`dequeueReusableAnnotationView(withIdentifier:for:)`](mkmapview/dequeuereusableannotationview(withidentifier_for_)~ab4e45.md) — Returns a reusable annotation view using the specified identifier with a specified existing annotation view, if possible.
- [`dequeueReusableAnnotationView(withIdentifier:)`](mkmapview/dequeuereusableannotationview(withidentifier_)~49fb2e.md) — Returns a reusable annotation view using its identifier.
- [`view(for:)`](mkmapview/view(for_)-33w8k~34291c.md) — Returns the annotation view associated with the specified annotation object, if any.
- [`MKMapViewDefaultClusterAnnotationViewReuseIdentifier`](mkmapviewdefaultclusterannotationviewreuseidentifier.md) — The default reuse identifier for the annotation view representing a cluster of annotations.
