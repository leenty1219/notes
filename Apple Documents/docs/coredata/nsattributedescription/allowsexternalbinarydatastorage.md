---
title: "allowsExternalBinaryDataStorage"
path: /documentation/coredata/nsattributedescription/allowsexternalbinarydatastorage
url: https://developer.apple.com/documentation/coredata/nsattributedescription/allowsexternalbinarydatastorage
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# allowsExternalBinaryDataStorage

*Instance Property*

A Boolean value that indicates whether the attribute allows external binary storage.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var allowsExternalBinaryDataStorage: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the attribute allows external binary storage, otherwise [`false`](../../swift/false.md). If this value is [`true`](../../swift/true.md), the corresponding attribute may be stored in a file external to the persistent store itself.

## See Also

### Configuring the behavior

- [`allowsCloudEncryption`](allowscloudencryption.md) — A Boolean value that determines whether to encrypt the attribute’s value.
- [`defaultValue`](defaultvalue.md) — The default value of the attribute.
- [`preservesValueInHistoryOnDeletion`](preservesvalueinhistoryondeletion.md) — A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.
- [`valueTransformerName`](valuetransformername.md) — The name of the transformer to use for the attribute value.
