---
title: "ComputedProperty(indexingKey:)"
path: /documentation/appintents/computedproperty(indexingkey:)
url: https://developer.apple.com/documentation/appintents/computedproperty(indexingkey:)
kind: macro
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ComputedProperty(indexingKey:)

*Macro*

A macro that adds a computed app entity property with get and set accessors.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
@attached(peer, names: prefixed(`$`), prefixed(`_`)) @attached(accessor, names: named(get), named(set)) macro ComputedProperty(indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>)
```

## Parameters

- `indexingKey`: A Spotlight attribute set key mapping for this property.

## Overview

A deferred property has a few trade-offs:

- The system doesn’t index it when you donate an [`IndexedEntity`](indexedentity.md) to a Spotlight index.
- The system doesn’t send it to Shortcuts or Siri automatically; it fetches the value only when needed.

## Example

```swift
struct Restaurant: AppEntity {
    var model: Menu

    @ComputedProperty(indexingKey: \.displayName)
    var menuItems: [MenuItem] {
        model.menuItems
    }
}
```

## See Also

### Property declarations

- [`ComputedProperty()`](computedproperty().md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:)`](computedproperty(title_)~52aeee.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(customIndexingKey:)`](computedproperty(customindexingkey_)~d71a71.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:customIndexingKey:)`](computedproperty(title_customindexingkey_)~2e9ce2.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:indexingKey:)`](computedproperty(title_indexingkey_)~85a1b3.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`DeferredProperty()`](deferredproperty().md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:)`](deferredproperty(title_)~4f5628.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(indexingKey:)`](deferredproperty(indexingkey_)~bb03d3.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:indexingKey:)`](deferredproperty(title_indexingkey_)~8d1e37.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`EntityProperty`](entityproperty.md) — A property wrapper that exposes the associated property to the system.
- [`EntityPropertyModifiers`](entitypropertymodifiers.md)
- [Property comparators](property-comparators.md) — Specify the type of comparison to perform during a property-matched query.
