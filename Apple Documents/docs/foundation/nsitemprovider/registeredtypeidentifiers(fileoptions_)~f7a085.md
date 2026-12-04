---
title: "registeredTypeIdentifiers(fileOptions:)"
path: /documentation/foundation/nsitemprovider/registeredtypeidentifiers(fileoptions:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeredtypeidentifiers(fileoptions:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# registeredTypeIdentifiers(fileOptions:)

*Instance Method*

Returns an array with a subset of type identifiers for the item provider, according to the specified file options, in the same order they were registered.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func registeredTypeIdentifiers(fileOptions: NSItemProviderFileOptions = []) -> [String]
```

## Parameters

- `fileOptions`: An array of [`NSItemProviderFileOptions`](../nsitemproviderfileoptions.md).

## Return Value

An array of type identifier strings.

## Discussion

To access the array of all registered UTIs, pass the value `0` in the `fileOptions` parameter.

## See Also

### Querying the provider’s contents

- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-3eig9~0d7226.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-40grc~eebfc9.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`hasItemConformingToTypeIdentifier(_:)`](hasitemconformingtotypeidentifier(__)~e33e8a.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier file options parameter with a value of zero.
- [`hasRepresentationConforming(toTypeIdentifier:fileOptions:)`](hasrepresentationconforming(totypeidentifier_fileoptions_)~2859de.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier and to specified open-in-place behavior.
- [`registeredTypeIdentifiers`](registeredtypeidentifiers.md) — Returns the array of type identifiers for the item provider, in the same order they were registered.
