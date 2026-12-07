---
title: "title"
path: /documentation/mapkit/mkannotation/title
url: https://developer.apple.com/documentation/mapkit/mkannotation/title
kind: property
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# title

*Instance Property*

The string containing the annotation’s title.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
optional var title: String? { get }
```

## Discussion

Use this optional property to supply a string that the annotation displays in the callout for the associated annotation view. If you specify a [`detailCalloutAccessoryView`](../mkannotationview/detailcalloutaccessoryview.md) object, setting the title isn’t required.

## See Also

### Title attributes

- [`subtitle`](subtitle.md) — The string containing the annotation’s subtitle.
