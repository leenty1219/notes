---
title: "valueTransformerName"
path: /documentation/coredata/nsattributedescription/valuetransformername
url: https://developer.apple.com/documentation/coredata/nsattributedescription/valuetransformername
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# valueTransformerName

*Instance Property*

The name of the transformer to use for the attribute value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var valueTransformerName: String? { get set }
```

## Discussion

The attribute must be of type `NSTransformedAttributeType`.

The transformer must output an `NSData` object from [`transformedValue(_:)`](../../foundation/valuetransformer/transformedvalue(__)~35d0f9.md) and must allow reverse transformations.

If this value is `nil`, Core Data uses a default a transformer that uses [`NSCoding`](../../foundation/nscoding.md) to archive and unarchive the attribute value.

## See Also

### Configuring the behavior

- [`allowsCloudEncryption`](allowscloudencryption.md) — A Boolean value that determines whether to encrypt the attribute’s value.
- [`allowsExternalBinaryDataStorage`](allowsexternalbinarydatastorage.md) — A Boolean value that indicates whether the attribute allows external binary storage.
- [`defaultValue`](defaultvalue.md) — The default value of the attribute.
- [`preservesValueInHistoryOnDeletion`](preservesvalueinhistoryondeletion.md) — A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.
