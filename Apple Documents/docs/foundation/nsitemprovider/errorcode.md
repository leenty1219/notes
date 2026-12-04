---
title: "NSItemProvider.ErrorCode"
path: /documentation/foundation/nsitemprovider/errorcode
url: https://developer.apple.com/documentation/foundation/nsitemprovider/errorcode
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSItemProvider.ErrorCode

*Enumeration*

The error codes that describe problems with consuming data from an item provider.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum ErrorCode
```

## Topics

### Constants

- [`NSItemProvider.ErrorCode.itemUnavailableError`](errorcode/itemunavailableerror.md) — An error code indicating that the requested data was unavailable from an item provider.
- [`NSItemProvider.ErrorCode.unavailableCoercionError`](errorcode/unavailablecoercionerror.md) — An error code indicating that the requested data type coercion is unavailable from an item provider.
- [`NSItemProvider.ErrorCode.unexpectedValueClassError`](errorcode/unexpectedvalueclasserror.md) — An error code indicating that type coercion to the requested class failed.
- [`NSItemProvider.ErrorCode.unknownError`](errorcode/unknownerror.md) — An error code indicating an unknown error with consuming data from an item provider.

### Initializers

- [`init(rawValue:)`](errorcode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NSItemProvider.CompletionHandler`](completionhandler.md) — A block that receives the item provider’s data.
- [`NSItemProvider.LoadHandler`](loadhandler.md) — A block that loads the item provider’s data and coerces it to the specified type.
- [Options Dictionary Key](../options-dictionary-key.md) — Keys indicating options to use when generating the item provider’s data.
- [Keys for Items Accessed in JavaScript Code](../keys-for-items-accessed-in-javascript-code.md) — Keys in property list items that the system recieves from or sends to JavaScript code.
- [`errorDomain`](errordomain.md) — The error domain associated with the item provider.
- [`NSItemProviderFileOptions`](../nsitemproviderfileoptions.md) — Data-access specifications that declare how to handle items.
- [`NSItemProviderReading`](../nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](../nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSItemProviderRepresentationVisibility`](../nsitemproviderrepresentationvisibility.md) — Specifications that control which categories of processes can see an item.
