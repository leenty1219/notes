---
title: "defaultQuery"
path: /documentation/appintents/appentity/defaultquery-4khg7
url: https://developer.apple.com/documentation/appintents/appentity/defaultquery-4khg7
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# defaultQuery

*Type Property*

The default query to use to retrieve entity property instances.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var defaultQuery: Self.DefaultQuery { get }
```

## Mentioned in

- [Defining app entities for your custom data types](../defining-app-entities-for-your-custom-data-types.md)

## Discussion

You can create a query that uses identifier, name and more. For additional information, see [`Query`](../../swiftdata/query.md).

## Default Implementations

### AppEntity Implementations

- [`defaultQuery`](defaultquery-3qobd.md)
- [`defaultQuery`](defaultquery-8vl7p.md)

## See Also

### Making the entity queryable

- [`DefaultQuery`](defaultquery-swift.associatedtype.md)
- [`defaultResolverSpecification`](defaultresolverspecification-2dpf2.md)
- [`defaultResolverSpecification`](defaultresolverspecification-589eq.md)
