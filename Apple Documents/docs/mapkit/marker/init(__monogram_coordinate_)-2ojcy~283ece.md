---
title: "init(_:monogram:coordinate:)"
path: /documentation/mapkit/marker/init(_:monogram:coordinate:)-2ojcy
url: https://developer.apple.com/documentation/mapkit/marker/init(_:monogram:coordinate:)-2ojcy
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:monogram:coordinate:)

*Initializer*

Creates a marker at the given location with the provided title key and monogram.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(_ titleKey: LocalizedStringKey, monogram: Text, coordinate: CLLocationCoordinate2D) where Label == Label<Text, Text>
```

## Parameters

- `titleKey`: The localized string key to use to lookup the title.
- `monogram`: A [`Text`](../../swiftui/text.md) view that contains up to three characters to display on the marker’s balloon.
- `coordinate`: The coordinate used to display the marker.

## See Also

### Creating a marker

- [`init(_:coordinate:)`](init(__coordinate_)-82942~67170a.md) — Creates a marker at the given location with the label you provide.
- [`init(_:image:coordinate:)`](init(__image_coordinate_)-36l1p~a7f262.md) — Creates a marker at the given location with the provided title and image resource to display as the balloon’s icon.
- [`init(_:systemImage:coordinate:)`](init(__systemimage_coordinate_)-50yl4~6d035d.md) — Creates a marker at the given location with the provided title and a system image the map displays as the balloon’s icon.
- [`init(_:coordinate:)`](init(__coordinate_)-8wxlv~90e763.md) — Creates a marker at the given location with the localized string key you provide.
- [`init(_:image:coordinate:)`](init(__image_coordinate_)-28mge~538aeb.md) — Creates a marker at the given location with the provided localized title and image resource to display as the balloon’s icon.
- [`init(_:monogram:coordinate:)`](init(__monogram_coordinate_)-21hql~1259df.md) — Creates a marker at the given location with the provided title string and monogram.
- [`init(_:systemImage:coordinate:)`](init(__systemimage_coordinate_)-2t4i0~deb665.md) — Creates a marker at the given location with a localized title, and a system image the map displays as the balloon’s icon.
- [`init(coordinate:label:)`](init(coordinate_label_)~c069d4.md) — Creates a marker at the given location with the provided label.
- [`init(item:)`](init(item_)~222d6a.md) — Creates a marker for a given map item using a MapKit-provided label.
