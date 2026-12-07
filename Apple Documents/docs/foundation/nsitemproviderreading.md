---
title: "NSItemProviderReading"
path: /documentation/foundation/nsitemproviderreading
url: https://developer.apple.com/documentation/foundation/nsitemproviderreading
kind: protocol
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSItemProviderReading

*Protocol*

The protocol for implementing a class to allow an item provider to create an instance of the class.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol NSItemProviderReading : NSObjectProtocol
```

## Overview

A destination app uses an object that conforms to this protocol to consume pasted or dropped items.

## Topics

### Creating an object from a pasted or dropped item

- [`object(withItemProviderData:typeIdentifier:)`](nsitemproviderreading/object(withitemproviderdata_typeidentifier_)~aa3d07.md) — Creates a new instance of a class using the given data and UTI string.

### Getting the readable type identifiers

- [`readableTypeIdentifiersForItemProvider`](nsitemproviderreading/readabletypeidentifiersforitemprovider.md) — An array of UTI strings representing the data types supported by the class.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
- [`NSMutableString`](nsmutablestring.md) — A dynamic plain-text Unicode string object.
- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.
- [`NSURL`](nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.
- [`NSUserActivity`](nsuseractivity.md) — A representation of the state of your app at a moment in time.

## See Also

### Constants

- [`NSItemProvider.CompletionHandler`](nsitemprovider/completionhandler.md) — A block that receives the item provider’s data.
- [`NSItemProvider.LoadHandler`](nsitemprovider/loadhandler.md) — A block that loads the item provider’s data and coerces it to the specified type.
- [Options Dictionary Key](options-dictionary-key.md) — Keys indicating options to use when generating the item provider’s data.
- [Keys for Items Accessed in JavaScript Code](keys-for-items-accessed-in-javascript-code.md) — Keys in property list items that the system recieves from or sends to JavaScript code.
- [`errorDomain`](nsitemprovider/errordomain.md) — The error domain associated with the item provider.
- [`NSItemProviderFileOptions`](nsitemproviderfileoptions.md) — Data-access specifications that declare how to handle items.
- [`NSItemProviderWriting`](nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSItemProviderRepresentationVisibility`](nsitemproviderrepresentationvisibility.md) — Specifications that control which categories of processes can see an item.
- [`NSItemProvider.ErrorCode`](nsitemprovider/errorcode.md) — The error codes that describe problems with consuming data from an item provider.
