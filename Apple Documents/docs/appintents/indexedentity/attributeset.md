---
title: "attributeSet"
path: /documentation/appintents/indexedentity/attributeset
url: https://developer.apple.com/documentation/appintents/indexedentity/attributeset
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# attributeSet

*Instance Property*

A custom attribute set that you include with your entity to improve search accuracy.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var attributeSet: CSSearchableItemAttributeSet { get }
```

## Mentioned in

- [Making app entities available in Spotlight](../making-app-entities-available-in-spotlight.md)

## Discussion

Use this property to include additional metadata in the index for your app entity. This property augments the set of declared properties in your entity that have an indexing key. The default implementation of this property provides an attribute set with the title, subtitle, and image values from the entity’s display representation.

## Default Implementations

### IndexedEntity Implementations

- [`attributeSet`](attributeset-15ddg.md) — A custom attribute set that you include with your entity to improve search accuracy.

## See Also

### Specifying entity-related attributes

- [`defaultAttributeSet`](defaultattributeset.md) — The default set of attributes to include with your app entity in the Spotlight index.
