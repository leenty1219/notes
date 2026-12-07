---
title: "ComputedProperty(title:customIndexingKey:)"
path: /documentation/appintents/computedproperty(title:customindexingkey:)
url: https://developer.apple.com/documentation/appintents/computedproperty(title:customindexingkey:)
kind: macro
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ComputedProperty(title:customIndexingKey:)

*Macro*

A macro that adds a computed app entity property with a get accessor and an optional set accessor.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
@attached(peer, names: prefixed(`$`), prefixed(`_`)) @attached(accessor, names: named(get), named(set)) macro ComputedProperty(title: LocalizedStringResource, customIndexingKey: CSCustomAttributeKey)
```

## Parameters

- `title`: A localized string resource describing the property for display in the user interface.
- `customIndexingKey`: A custom Spotlight attribute set key for this property.

## Example

```swift
struct Restaurant: AppEntity {
    var model: Menu

    @ComputedProperty(title: "Menu Items", customIndexingKey: \.myCustomKey)
    var menuItems: [MenuItem] {
        model.menuItems
    }
}
```

## See Also

### Property declarations

- [`ComputedProperty()`](computedproperty().md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:)`](computedproperty(title_)~52aeee.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(indexingKey:)`](computedproperty(indexingkey_)~1d7e31.md) — A macro that adds a computed app entity property with get and set accessors.
- [`ComputedProperty(customIndexingKey:)`](computedproperty(customindexingkey_)~d71a71.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`ComputedProperty(title:indexingKey:)`](computedproperty(title_indexingkey_)~85a1b3.md) — A macro that adds a computed app entity property with a get accessor and an optional set accessor.
- [`DeferredProperty()`](deferredproperty().md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:)`](deferredproperty(title_)~4f5628.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(indexingKey:)`](deferredproperty(indexingkey_)~bb03d3.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`DeferredProperty(title:indexingKey:)`](deferredproperty(title_indexingkey_)~8d1e37.md) — A macro that adds an asynchronous app entity property with an asynchronous get accessor.
- [`EntityProperty`](entityproperty.md) — A property wrapper that exposes the associated property to the system.
- [`EntityPropertyModifiers`](entitypropertymodifiers.md)
- [Property comparators](property-comparators.md) — Specify the type of comparison to perform during a property-matched query.
