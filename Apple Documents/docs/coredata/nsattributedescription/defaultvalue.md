---
title: "defaultValue"
path: /documentation/coredata/nsattributedescription/defaultvalue
url: https://developer.apple.com/documentation/coredata/nsattributedescription/defaultvalue
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# defaultValue

*Instance Property*

The default value of the attribute.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var defaultValue: Any? { get set }
```

## Discussion

Default values are retained by a managed object model, not copied. This means that attribute values do not have to implement the `NSCopying` protocol, however it also means that you should not modify any objects after they have been set as default values.

### Special Considerations

Setting the default value raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Configuring the behavior

- [`allowsCloudEncryption`](allowscloudencryption.md) — A Boolean value that determines whether to encrypt the attribute’s value.
- [`allowsExternalBinaryDataStorage`](allowsexternalbinarydatastorage.md) — A Boolean value that indicates whether the attribute allows external binary storage.
- [`preservesValueInHistoryOnDeletion`](preservesvalueinhistoryondeletion.md) — A Boolean value that indicates whether the attribute records its value in the persistent history transaction for a managed object’s deletion.
- [`valueTransformerName`](valuetransformername.md) — The name of the transformer to use for the attribute value.
