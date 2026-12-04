---
title: "value(for:)"
path: /documentation/coredata/nsincrementalstorenode/value(for:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstorenode/value(for:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# value(for:)

*Instance Method*

Returns the value for the given property.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func value(for prop: NSPropertyDescription) -> Any?
```

## Parameters

- `prop`: A property description for one of the properties in the receiver.

## Return Value

The value for the property specified by `prop`. May return an instance of `NSNull` for to-one relationships.

## Discussion

If a relationship is `nil`, you should create a new value by invoking `newValueForRelationship:forObjectWithID:withContext:error:` on the `NSPersistentStore` object.

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The object ID that identifies the data stored by the receiver.
- [`update(withValues:version:)`](update(withvalues_version_)~39f6e1.md) — Update the values and version to reflect new data being saved to or loaded from the external store.
- [`version`](version.md) — The version of data in the receiver.
