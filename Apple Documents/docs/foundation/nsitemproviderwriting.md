---
title: "NSItemProviderWriting"
path: /documentation/foundation/nsitemproviderwriting
url: https://developer.apple.com/documentation/foundation/nsitemproviderwriting
kind: protocol
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSItemProviderWriting

*Protocol*

The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol NSItemProviderWriting : NSObjectProtocol
```

## Overview

A source app uses an object that conforms to this protocol to initialize an item provider for a copied or dragged item.

## Topics

### Loading data

- [`loadData(withTypeIdentifier:forItemProviderCompletionHandler:)`](nsitemproviderwriting/loaddata(withtypeidentifier_foritemprovidercompletionhandler_)~8abc01.md) — Loads data of a particular type, identified by the given UTI.

### Getting the writable type identifiers

- [`writableTypeIdentifiersForItemProvider`](nsitemproviderwriting/writabletypeidentifiersforitemprovider-swift.type.property.md) — An array of UTI strings representing the types of data that can be loaded for an item provider.
- [`writableTypeIdentifiersForItemProvider`](nsitemproviderwriting/writabletypeidentifiersforitemprovider-swift.property.md) — An array of UTI strings representing the types of data that can be loaded for an item provider.

### Getting the representation visibility specification

- [`itemProviderVisibilityForRepresentation(withTypeIdentifier:)`](nsitemproviderwriting/itemprovidervisibilityforrepresentation(withtypeidentifier_)-swift.type.method~30c80b.md) — Asks the item provider for the default representation visibility specification for the given UTI.
- [`itemProviderVisibilityForRepresentation(withTypeIdentifier:)`](nsitemproviderwriting/itemprovidervisibilityforrepresentation(withtypeidentifier_)-swift.method~6e43d9.md) — Asks the item provider for the representation visibility specification for the given UTI.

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
- [`NSItemProviderReading`](nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderRepresentationVisibility`](nsitemproviderrepresentationvisibility.md) — Specifications that control which categories of processes can see an item.
- [`NSItemProvider.ErrorCode`](nsitemprovider/errorcode.md) — The error codes that describe problems with consuming data from an item provider.
