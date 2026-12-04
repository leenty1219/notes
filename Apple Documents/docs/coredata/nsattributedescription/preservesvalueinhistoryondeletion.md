---
title: "preservesValueInHistoryOnDeletion"
path: /documentation/coredata/nsattributedescription/preservesvalueinhistoryondeletion
url: https://developer.apple.com/documentation/coredata/nsattributedescription/preservesvalueinhistoryondeletion
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# preservesValueInHistoryOnDeletion

*Instance Property*

A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var preservesValueInHistoryOnDeletion: Bool { get set }
```

## See Also

### Configuring the behavior

- [`allowsCloudEncryption`](allowscloudencryption.md) — A Boolean value that determines whether to encrypt the attribute’s value.
- [`allowsExternalBinaryDataStorage`](allowsexternalbinarydatastorage.md) — A Boolean value that indicates whether the attribute allows external binary storage.
- [`defaultValue`](defaultvalue.md) — The default value of the attribute.
- [`valueTransformerName`](valuetransformername.md) — The name of the transformer to use for the attribute value.
