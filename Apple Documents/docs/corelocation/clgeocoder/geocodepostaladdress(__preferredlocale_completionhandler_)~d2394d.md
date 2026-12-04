---
title: "geocodePostalAddress(_:preferredLocale:completionHandler:)"
path: /documentation/corelocation/clgeocoder/geocodepostaladdress(_:preferredlocale:completionhandler:)
url: https://developer.apple.com/documentation/corelocation/clgeocoder/geocodepostaladdress(_:preferredlocale:completionhandler:)
kind: method
module: Core Location
platforms: "iOS 11.0+ (deprecated 26.0), iPadOS 11.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.13+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 4.0+ (deprecated 26.0)"
---

# geocodePostalAddress(_:preferredLocale:completionHandler:)

*Instance Method*

Submits a forward-geocoding requesting using the specified locale and Contacts framework information.

**Availability:** iOS 11.0+ (deprecated 26.0), iPadOS 11.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.13+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 4.0+ (deprecated 26.0)

```swift
func geocodePostalAddress(_ postalAddress: CNPostalAddress, preferredLocale locale: Locale?, completionHandler: @escaping @Sendable ([CLPlacemark]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func geocodePostalAddress(_ postalAddress: CNPostalAddress, preferredLocale locale: Locale?) async throws -> [CLPlacemark]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `postalAddress`: A postal address from the Contacts framework.
- `locale`: The locale of the postal address. Specify `nil` to use the current locale of the user.
- `completionHandler`: The handler block to execute with the results. The geocoder executes this handler regardless of whether the request was successful or unsuccessful. For more information on the format of this block, see [`CLGeocodeCompletionHandler`](../clgeocodecompletionhandler.md).

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func geocodePostalAddress(_ postalAddress: CNPostalAddress, preferredLocale locale: Locale?) async throws -> [CLPlacemark]
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

This method submits the specified location data to the geocoding server asynchronously and returns. When the request completes, the geocoder executes the provided completion handler on the main thread.

After initiating a forward-geocoding request, do not attempt to initiate another reverse- or forward-geocoding request. Geocoding requests are rate-limited for each app, so making too many requests in a short period of time may cause some of the requests to fail. When the maximum rate is exceeded, the geocoder passes an error object with the value [`network`](../clerror-swift.struct/network.md) to your completion handler.

## See Also

### Geocoding an address

- [`geocodeAddressString(_:in:preferredLocale:completionHandler:)`](geocodeaddressstring(__in_preferredlocale_completionhandler_)~e78b7b.md) — Submits a forward-geocoding requesting using the specified address string and locale information. *(deprecated)*
- [`geocodeAddressString(_:completionHandler:)`](geocodeaddressstring(__completionhandler_)~3ea831.md) — Submits a forward-geocoding request using the specified string. *(deprecated)*
- [`geocodeAddressString(_:in:completionHandler:)`](geocodeaddressstring(__in_completionhandler_)~c720d2.md) — Submits a forward-geocoding request using the specified string and region information. *(deprecated)*
- [`geocodePostalAddress(_:completionHandler:)`](geocodepostaladdress(__completionhandler_)~4a2de0.md) — Submits a forward-geocoding requesting using the specified Contacts framework information. *(deprecated)*
- [`geocodeAddressDictionary(_:completionHandler:)`](geocodeaddressdictionary(__completionhandler_)~abcc69.md) — Submits a forward-geocoding request using the specified address dictionary. *(deprecated)*
