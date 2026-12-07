---
title: "allowsCloudEncryption"
path: /documentation/coredata/nsattributedescription/allowscloudencryption
url: https://developer.apple.com/documentation/coredata/nsattributedescription/allowscloudencryption
kind: property
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# allowsCloudEncryption

*Instance Property*

A Boolean value that determines whether to encrypt the attribute’s value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var allowsCloudEncryption: Bool { get set }
```

## Mentioned in

- [Configuring Attributes](../configuring-attributes.md)

## Discussion

Set this property to [`true`](../../swift/true.md) to store the attribute’s value in an encrypted form in iCloud. Only use this property with new attributes. Core Data doesn’t support encrypting attributes that already exist in your CloudKit schema, or attributes that represent relationships between entities.

You can also set this property using the Allow Cloud Encryption attribute in the Attributes inspector of the Core Data model editor.

> **Important**
>
>  Attributes can’t change their encryption state after you promote them to your production CloudKit schema. If you choose to encrypt an attribute, it always remains that way.

## See Also

### Configuring the behavior

- [`allowsExternalBinaryDataStorage`](allowsexternalbinarydatastorage.md) — A Boolean value that indicates whether the attribute allows external binary storage.
- [`defaultValue`](defaultvalue.md) — The default value of the attribute.
- [`preservesValueInHistoryOnDeletion`](preservesvalueinhistoryondeletion.md) — A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.
- [`valueTransformerName`](valuetransformername.md) — The name of the transformer to use for the attribute value.
