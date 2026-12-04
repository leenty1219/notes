---
title: "AVURLAsset"
path: /documentation/avfoundation/avurlasset
url: https://developer.apple.com/documentation/avfoundation/avurlasset
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVURLAsset

*Class*

An asset that represents media at a local or remote URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVURLAsset
```

## Overview

This class is a concrete subclass of [`AVAsset`](avasset.md). When you create an asset as shown below, the system creates and returns an instance of [`AVURLAsset`](avurlasset.md).

```swift
// A local or remote asset URL.
guard let url: URL = Bundle.main.url(forResource: "Image",
                                     withExtension: "png") else { return }
let asset = AVAsset(url: url)
```

In many cases, this is an appropriate way to create asset instances, but you can also directly instantiate an [`AVURLAsset`](avurlasset.md) when you need more fine-grained control over its initialization. The initializer for [`AVURLAsset`](avurlasset.md) accepts an options dictionary, which you use to customize the asset’s initialization for your particular purpose. For example, if you’re creating an asset for an HLS stream, you may want to prevent it from retrieving its media when it connects over a cellular network. You can do this by providing the initialization option and value as shown below.

```swift
let url: URL = // A remote asset URL.
let options = [AVURLAssetAllowsCellularAccessKey: false]
let asset = AVURLAsset(url: url, options: options)
```

## Topics

### Creating an asset

- [`init(url:)`](avurlasset/init(url_)~0e5440.md) — Creates an asset that models the media at the specified URL.
- [`init(url:options:)`](avurlasset/init(url_options_)-2x8uu~30ab5a.md) — Creates an asset that models the media resource at the specified URL.
- [Initialization options](avurlasset-initialization-options.md) — Specify options to configure the initialization of a media asset.

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-44ptx.md) — The tracks an asset contains.
- [`findCompatibleTrack(for:completionHandler:)`](avurlasset/findcompatibletrack(for_completionhandler_)~1eecc2.md) — Loads an asset track from which you can insert any time range into the composition track.

### Loading variants

- [`variants`](avpartialasyncproperty/variants.md) — An array of variants that an asset contains.

### Determining supported media types

- [`audiovisualTypes()`](avurlasset/audiovisualtypes().md) — Returns an array of the file types the asset supports. *(deprecated)*
- [`audiovisualMIMETypes()`](avurlasset/audiovisualmimetypes().md) — Returns an array of the MIME types the asset supports.
- [`isPlayableExtendedMIMEType(_:)`](avurlasset/isplayableextendedmimetype(__)~a83c69.md) — Returns a Boolean value that indicates whether the asset is playable with the specified codecs and container type.
- [`audiovisualContentTypes`](avurlasset/audiovisualcontenttypes.md) — Provides the content types the AVURLAsset class understands.

### Assisting with resource loading

- [`resourceLoader`](avurlasset/resourceloader.md) — The resource loader for the asset.
- [`mayRequireContentKeysForMediaDataProcessing`](avurlasset/mayrequirecontentkeysformediadataprocessing.md) — A Boolean value that indicates whether you can add this asset as a content key recipient to a content key session.

### Working with offline assets

- [`assetCache`](avurlasset/assetcache.md) — The asset’s associated asset cache, if it exists.

### Accessing the media URL

- [`url`](avurlasset/url.md) — A URL to the asset’s media.

### Accessing asset variants

- [`variants`](avurlasset/variants.md) — An array of variants that an asset contains. *(deprecated)*

### Accessing compatible tracks

- [`compatibleTrack(for:)`](avurlasset/compatibletrack(for_)~810491.md) — Returns an asset track from which you can insert any time range into a given composition track. *(deprecated)*

### Accessing the session identifier

- [`httpSessionIdentifier`](avurlasset/httpsessionidentifier.md) — A session identifier that the asset sends in HTTP requests that it makes.

### Accessing Media Extension properties

- [`mediaExtensionProperties`](avurlasset/mediaextensionproperties.md) — The properties of the media extension format reader that decodes the asset.
- [`AVMediaExtensionProperties`](avmediaextensionproperties.md) — An object that describes a Media Extension.

### Initializers

- [`init(URL:options:)`](avurlasset/init(url_options_)-1t08s~56a599.md)
- [`init(URL:options:)`](avurlasset/init(url_options_)-4zhx7~b00ed7.md)

## Relationships

### Inherits From

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.

### Inherited By

- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`AVContentKeyRecipient`](avcontentkeyrecipient.md) — A protocol for requiring decryption keys for media data.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSItemProviderReading`](../foundation/nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](../foundation/nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Assets

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.
- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.
- [`AVAssetTrackSegment`](avassettracksegment.md) — An object that represents a time range segment of an asset track.
- [`AVAssetTrackGroup`](avassettrackgroup.md) — A group of related tracks in an asset.
