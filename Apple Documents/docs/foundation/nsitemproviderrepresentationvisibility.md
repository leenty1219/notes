---
title: "NSItemProviderRepresentationVisibility"
path: /documentation/foundation/nsitemproviderrepresentationvisibility
url: https://developer.apple.com/documentation/foundation/nsitemproviderrepresentationvisibility
kind: enum
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSItemProviderRepresentationVisibility

*Enumeration*

Specifications that control which categories of processes can see an item.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum NSItemProviderRepresentationVisibility
```

## Topics

### Enumeration Cases

- [`NSItemProviderRepresentationVisibility.all`](nsitemproviderrepresentationvisibility/all.md) — A representation visibility specification conferring item visibility to all processes.
- [`NSItemProviderRepresentationVisibility.group`](nsitemproviderrepresentationvisibility/group.md) — A representation visibility specification confining item visibility to the app’s app group.
- [`NSItemProviderRepresentationVisibility.ownProcess`](nsitemproviderrepresentationvisibility/ownprocess.md) — A representation visibility specification confining item visibility to the app that is the source of the item.
- [`NSItemProviderRepresentationVisibility.team`](nsitemproviderrepresentationvisibility/team.md) — A representation visibility specification confining item visibility to processes created by the app’s development team.

### Initializers

- [`init(rawValue:)`](nsitemproviderrepresentationvisibility/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NSItemProvider.CompletionHandler`](nsitemprovider/completionhandler.md) — A block that receives the item provider’s data.
- [`NSItemProvider.LoadHandler`](nsitemprovider/loadhandler.md) — A block that loads the item provider’s data and coerces it to the specified type.
- [Options Dictionary Key](options-dictionary-key.md) — Keys indicating options to use when generating the item provider’s data.
- [Keys for Items Accessed in JavaScript Code](keys-for-items-accessed-in-javascript-code.md) — Keys in property list items that the system recieves from or sends to JavaScript code.
- [`errorDomain`](nsitemprovider/errordomain.md) — The error domain associated with the item provider.
- [`NSItemProviderFileOptions`](nsitemproviderfileoptions.md) — Data-access specifications that declare how to handle items.
- [`NSItemProviderReading`](nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSItemProvider.ErrorCode`](nsitemprovider/errorcode.md) — The error codes that describe problems with consuming data from an item provider.
