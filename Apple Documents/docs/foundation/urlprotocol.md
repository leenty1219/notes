---
title: "URLProtocol"
path: /documentation/foundation/urlprotocol
url: https://developer.apple.com/documentation/foundation/urlprotocol
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLProtocol

*Class*

An abstract class that handles the loading of protocol-specific URL data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLProtocol
```

## Overview

Don’t instantiate a [`URLProtocol`](urlprotocol.md) subclass directly. Instead, create subclasses for any custom protocols or URL schemes that your app supports. When a download starts, the system creates the appropriate protocol object to handle the corresponding URL request. You define your protocol class and call the [`registerClass(_:)`](urlprotocol/registerclass(__)~88e05f.md) class method during your app’s launch time so that the system is aware of your protocol.

> **Note**
>
>  You cannot use this class to define custom URL schemes and protocols in watchOS 2 and later.

To support the customization of protocol-specific requests, create extensions to the [`URLRequest`](urlrequest.md) class to provide any custom API that you need. You can store and retrieve protocol-specific request data by using [`URLProtocol`](urlprotocol.md)’s class methods [`property(forKey:in:)`](urlprotocol/property(forkey_in_)~2c2691.md) and [`setProperty(_:forKey:in:)`](urlprotocol/setproperty(__forkey_in_)~843a12.md).

Create a [`URLResponse`](urlresponse.md) for each request your subclass processes successfully. You may want to create a custom [`URLResponse`](urlresponse.md) class to provide protocol specific information.

### Subclassing notes

When overriding methods of this class, be aware that methods that take a `task` parameter are preferred by the system to those that do not. Therefore, you should override the task-based methods when subclassing, as follows:

Swift:

- Initialization — Override [`init(task:cachedResponse:client:)`](urlprotocol/init(task_cachedresponse_client_)~a22d88.md) instead of or in addition to [`init(request:cachedResponse:client:)`](urlprotocol/init(request_cachedresponse_client_)~53415f.md). Also override the task-based [`canInit(with:)`](urlprotocol/caninit(with_)-18gbo~f5e52f.md) instead of or in addition to the request-based [`canInit(with:)`](urlprotocol/caninit(with_)-76brg~e9973b.md).

Objective-C:

- Initialization — Override [`canInit(with:)`](urlprotocol/caninit(with_)-18gbo~f5e52f.md) and [`init(task:cachedResponse:client:)`](urlprotocol/init(task_cachedresponse_client_)~a22d88.md) instead of or in addition to [`canInit(with:)`](urlprotocol/caninit(with_)-76brg~e9973b.md) and [`init(request:cachedResponse:client:)`](urlprotocol/init(request_cachedresponse_client_)~53415f.md).

## Topics

### Creating protocol objects

- [`init(request:cachedResponse:client:)`](urlprotocol/init(request_cachedresponse_client_)~53415f.md) — Creates a URL protocol instance to handle the request.
- [`init(task:cachedResponse:client:)`](urlprotocol/init(task_cachedresponse_client_)~a22d88.md) — Creates a URL protocol instance to handle the task.

### Registering and unregistering protocol classes

- [`registerClass(_:)`](urlprotocol/registerclass(__)~88e05f.md) — Attempts to register a subclass of [`URLProtocol`](urlprotocol.md), making it visible to the URL loading system.
- [`unregisterClass(_:)`](urlprotocol/unregisterclass(__)~4e6ee0.md) — Unregisters the specified subclass of [`URLProtocol`](urlprotocol.md).

### Determining If a subclass can handle a request

- [`canInit(with:)`](urlprotocol/caninit(with_)-76brg~e9973b.md) — Determines whether the protocol subclass can handle the specified request.
- [`canInit(with:)`](urlprotocol/caninit(with_)-18gbo~f5e52f.md) — Determines whether the protocol subclass can handle the specified task.

### Getting and setting request properties

- [`property(forKey:in:)`](urlprotocol/property(forkey_in_)~2c2691.md) — Fetches the property associated with the specified key in the specified request.
- [`setProperty(_:forKey:in:)`](urlprotocol/setproperty(__forkey_in_)~843a12.md) — Sets the property associated with the specified key in the specified request.
- [`removeProperty(forKey:in:)`](urlprotocol/removeproperty(forkey_in_)~9badd1.md) — Removes the property associated with the specified key in the specified request.

### Providing a canonical version of a request

- [`canonicalRequest(for:)`](urlprotocol/canonicalrequest(for_)~1e6bc8.md) — Returns a canonical version of the specified request.

### Determining if requests are cache equivalent

- [`requestIsCacheEquivalent(_:to:)`](urlprotocol/requestiscacheequivalent(__to_)~4944c7.md) — A Boolean value indicating whether two requests are equivalent for cache purposes.

### Starting and stopping downloads

- [`startLoading()`](urlprotocol/startloading().md) — Starts protocol-specific loading of the request.
- [`stopLoading()`](urlprotocol/stoploading().md) — Stops protocol-specific loading of the request.

### Getting protocol attributes

- [`cachedResponse`](urlprotocol/cachedresponse.md) — The protocol’s cached response.
- [`client`](urlprotocol/client.md) — The object the protocol uses to communicate with the URL loading system.
- [`URLProtocolClient`](urlprotocolclient.md) — The interface used by [`URLProtocol`](urlprotocol.md) subclasses to communicate with the URL Loading System.
- [`request`](urlprotocol/request.md) — The protocol’s request.
- [`task`](urlprotocol/task.md) — The protocol’s task.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Supporting custom protocols

- [`protocolClasses`](urlsessionconfiguration/protocolclasses.md) — An array of extra protocol subclasses that handle requests in a session.
