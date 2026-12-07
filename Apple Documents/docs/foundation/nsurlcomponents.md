---
title: "NSURLComponents"
path: /documentation/foundation/nsurlcomponents
url: https://developer.apple.com/documentation/foundation/nsurlcomponents
kind: class
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLComponents

*Class*

An object that parses URLs into and constructs URLs from their constituent parts.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSURLComponents
```

## Overview

In Swift, this object bridges to [`URLComponents`](urlcomponents.md); use [`NSURLComponents`](nsurlcomponents.md) when you need reference semantics or other Foundation-specific behavior.

The [`NSURLComponents`](nsurlcomponents.md) class is a class that is designed to parse URLs based on [RFC 3986](http://www.ietf.org/rfc/rfc3986.txt) and to construct URLs from their constituent parts. Its behavior differs subtly from the [`NSURL`](nsurl.md) class, which conforms to older RFCs. However, you can easily obtain an [`NSURL`](nsurl.md) object based on the contents of a URL components object or vice versa.

You create a URL components object in one of three ways: from an [`NSString`](nsstring.md) object that contains a URL, from an [`NSURL`](nsurl.md) object, or from scratch by using the default initializer. From there, you can modify the URL’s individual components and subcomponents by modifying various properties, either in unencoded form or in URL-encoded form. If you set the unencoded property, you can then obtain the encoded equivalent by reading the encoded property value and vice versa.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`URLComponents`](urlcomponents.md) structure, which bridges to the [`NSURLComponents`](nsurlcomponents.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating URL components

- [`init()`](nsurlcomponents/init().md) — Creates a URL components object with all components left undefined.
- [`init(string:)`](nsurlcomponents/init(string_)~61b880.md) — Creates a URL components object by parsing a URL in string form.
- [`init(string:encodingInvalidCharacters:)`](nsurlcomponents/init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(url:resolvingAgainstBaseURL:)`](nsurlcomponents/init(url_resolvingagainstbaseurl_)-3bbte~4f95cf.md) — Creates a URL components object by parsing the URL from an `NSURL` object.

### Getting the URL

- [`string`](nsurlcomponents/string.md) — A URL derived from the components object, in string form.
- [`url`](nsurlcomponents/url.md) — A URL object derived from the components object.
- [`url(relativeTo:)`](nsurlcomponents/url(relativeto_)~f2f3b8.md) — Returns a URL object derived from the components object.

### Accessing components in native format

- [`fragment`](nsurlcomponents/fragment.md) — The fragment URL component (the part after a `#` symbol), or nil if not present.
- [`host`](nsurlcomponents/host.md) — The host URL subcomponent, or nil if not present.
- [`encodedHost`](nsurlcomponents/encodedhost.md) — The host subcomponent, percent-encoded.
- [`password`](nsurlcomponents/password.md) — The password URL subcomponent, or nil if not present.
- [`path`](nsurlcomponents/path.md) — The path URL component, or nil if not present.
- [`port`](nsurlcomponents/port.md) — The port number URL component, or nil if not present.
- [`query`](nsurlcomponents/query.md) — The query URL component as a string, or nil if not present.
- [`queryItems`](nsurlcomponents/queryitems.md) — The query URL component as an array of name/value pairs.
- [`scheme`](nsurlcomponents/scheme.md) — The scheme URL component, or nil if not present.
- [`user`](nsurlcomponents/user.md) — The username URL subcomponent, or nil if not present.

### Accessing components in URL-encoded format

- [`percentEncodedFragment`](nsurlcomponents/percentencodedfragment.md) — The fragment URL component (the part after a `#` symbol) expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedHost`](nsurlcomponents/percentencodedhost.md) — The host URL subcomponent expressed as a URL-encoded string, or `nil` if not present. *(deprecated)*
- [`percentEncodedPassword`](nsurlcomponents/percentencodedpassword.md) — The password URL subcomponent expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedPath`](nsurlcomponents/percentencodedpath.md) — The path URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedQuery`](nsurlcomponents/percentencodedquery.md) — The query URL component expressed as a URL-encoded string, or `nil` if not present.
- [`percentEncodedUser`](nsurlcomponents/percentencodeduser.md) — The username URL subcomponent expressed as a URL-encoded string, or `nil` if not present.

### Locating components in the URL string representation

- [`percentEncodedQueryItems`](nsurlcomponents/percentencodedqueryitems.md)
- [`rangeOfFragment`](nsurlcomponents/rangeoffragment.md) — Returns the character range of the fragment in the string returned by the string property.
- [`rangeOfHost`](nsurlcomponents/rangeofhost.md) — Returns the character range of the host in the string returned by the string property.
- [`rangeOfPassword`](nsurlcomponents/rangeofpassword.md) — Returns the character range of the password in the string returned by the string property.
- [`rangeOfPath`](nsurlcomponents/rangeofpath.md) — Returns the character range of the path in the string returned by the string property.
- [`rangeOfPort`](nsurlcomponents/rangeofport.md) — Returns the character range of the port in the string returned by the string property.
- [`rangeOfQuery`](nsurlcomponents/rangeofquery.md) — Returns the character range of the query in the string returned by the string property.
- [`rangeOfScheme`](nsurlcomponents/rangeofscheme.md) — Returns the character range of the scheme in the string returned by the string property.
- [`rangeOfUser`](nsurlcomponents/rangeofuser.md) — Returns the character range of the user in the string returned by the string property.

### Initializers

- [`init(URL:resolvingAgainstBaseURL:)`](nsurlcomponents/init(url_resolvingagainstbaseurl_)-5k5ld~f49a62.md)
- [`init(URL:resolvingAgainstBaseURL:)`](nsurlcomponents/init(url_resolvingagainstbaseurl_)-6mpr5~4d03a8.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
