---
title: "IntentItem"
path: /documentation/appintents/intentitem
url: https://developer.apple.com/documentation/appintents/intentitem
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentItem

*Structure*

A type describing a value returned from a dynamic options provider, plus information about how to display it to users.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentItem<Value> where Value : _IntentValue
```

## Topics

### Initializers

- [`init(_:)`](intentitem/init(__)~00a2b9.md) — Initialize an `IntentItem` and use `displayRepresentation` from `value`
- [`init(_:title:subtitle:image:)`](intentitem/init(__title_subtitle_image_)~fddd0f.md) — Creates an item with the specified value and visual attributes.

### Instance Properties

- [`description`](intentitem/description.md)
- [`value`](intentitem/value.md)

### Enumerations

- [`IntentItem.Builder`](intentitem/builder.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Items and collections

- [`IntentItemCollection`](intentitemcollection.md) — Return this object to provide an advanced list of options, optionally divided in sections.
- [`IntentItemSection`](intentitemsection.md) — An object you use to divide dynamic options into sections.
- [`IntentCollectionSize`](intentcollectionsize.md)
- [`IntentResponseStream`](intentresponsestream.md)
