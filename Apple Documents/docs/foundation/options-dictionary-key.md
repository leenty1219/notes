---
title: "Options Dictionary Key"
path: /documentation/foundation/options-dictionary-key
url: https://developer.apple.com/documentation/foundation/options-dictionary-key
kind: collectionGroup
module: Foundation
---

# Options Dictionary Key

*API Collection*

Keys indicating options to use when generating the item provider’s data.

## Overview

Keys are used in the dictionary passed to the `options` parameter of a [`NSItemProvider.LoadHandler`](nsitemprovider/loadhandler.md) block.

## Topics

### Constants

- [`NSItemProviderPreferredImageSizeKey`](nsitemproviderpreferredimagesizekey.md) — A key provided to the options dictionary to indicate a preferred image size.

## See Also

### Constants

- [`NSItemProvider.CompletionHandler`](nsitemprovider/completionhandler.md) — A block that receives the item provider’s data.
- [`NSItemProvider.LoadHandler`](nsitemprovider/loadhandler.md) — A block that loads the item provider’s data and coerces it to the specified type.
- [Keys for Items Accessed in JavaScript Code](keys-for-items-accessed-in-javascript-code.md) — Keys in property list items that the system recieves from or sends to JavaScript code.
- [`errorDomain`](nsitemprovider/errordomain.md) — The error domain associated with the item provider.
- [`NSItemProviderFileOptions`](nsitemproviderfileoptions.md) — Data-access specifications that declare how to handle items.
- [`NSItemProviderReading`](nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSItemProviderRepresentationVisibility`](nsitemproviderrepresentationvisibility.md) — Specifications that control which categories of processes can see an item.
- [`NSItemProvider.ErrorCode`](nsitemprovider/errorcode.md) — The error codes that describe problems with consuming data from an item provider.
