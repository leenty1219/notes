---
title: "IntentItemSection"
path: /documentation/appintents/intentitemsection
url: https://developer.apple.com/documentation/appintents/intentitemsection
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentItemSection

*Structure*

An object you use to divide dynamic options into sections.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentItemSection<Result> where Result : _IntentValue
```

## Overview

The system returns an `IntentItemSection` within an [`IntentItemCollection`](intentitemcollection.md).

## Topics

### Initializers

- [`init(_:items:)`](intentitemsection/init(__items_)-2frw8~47419d.md)
- [`init(_:items:)`](intentitemsection/init(__items_)-8p4y0~5c021d.md)
- [`init(_:itemsBuilder:)`](intentitemsection/init(__itemsbuilder_)~8023e8.md)
- [`init(_:subtitle:image:itemsBuilder:)`](intentitemsection/init(__subtitle_image_itemsbuilder_)~d5f3dd.md)
- [`init(items:)`](intentitemsection/init(items_)~a59d7f.md)
- [`init(title:items:)`](intentitemsection/init(title_items_)~543ad6.md) *(deprecated)*

### Instance Properties

- [`description`](intentitemsection/description.md)
- [`items`](intentitemsection/items.md)

### Enumerations

- [`IntentItemSection.Builder`](intentitemsection/builder.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Items and collections

- [`IntentItem`](intentitem.md) — A type describing a value returned from a dynamic options provider, plus information about how to display it to users.
- [`IntentItemCollection`](intentitemcollection.md) — Return this object to provide an advanced list of options, optionally divided in sections.
- [`IntentCollectionSize`](intentcollectionsize.md)
- [`IntentResponseStream`](intentresponsestream.md)
