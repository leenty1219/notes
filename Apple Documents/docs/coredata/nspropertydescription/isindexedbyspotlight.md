---
title: "isIndexedBySpotlight"
path: /documentation/coredata/nspropertydescription/isindexedbyspotlight
url: https://developer.apple.com/documentation/coredata/nspropertydescription/isindexedbyspotlight
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isIndexedBySpotlight

*Instance Property*

A Boolean value that indicates whether Core Data adds the property’s value to the Core Spotlight index.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isIndexedBySpotlight: Bool { get set }
```

## Discussion

> **Important**
>
>  If you set this property to [`true`](../../swift/true.md) for a property description that describes a relationship, you must override [`attributeSet(for:)`](../nscoredatacorespotlightdelegate/attributeset(for_)~6e6c6e.md) in your Core Spotlight delegate and return the necessary set of attributes. Core Data doesn’t automatically infer indexable information for relationships.

You can also set this property using the Index in Spotlight attribute in the Attributes inspector of the Core Data model editor.

## See Also

### Specifying Spotlight Support

- [`isStoredInExternalRecord`](isstoredinexternalrecord.md) — A Boolean value that indicates whether to write the property’s data in an external record file that corresponds to the managed object. *(deprecated)*
