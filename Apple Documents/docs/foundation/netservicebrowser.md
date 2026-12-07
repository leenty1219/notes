---
title: "NetServiceBrowser"
path: /documentation/foundation/netservicebrowser
url: https://developer.apple.com/documentation/foundation/netservicebrowser
kind: class
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# NetServiceBrowser

*Class*

A network service browser that finds published services on a network using multicast DNS.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
class NetServiceBrowser
```

## Overview

Services can range from standard services, such as HTTP and FTP, to custom services defined by other applications. You can use a network service browser in your code to obtain the list of accessible domains and then to obtain an [`NetService`](netservice.md) object for each discovered service. Each network service browser performs one search at a time, so if you want to perform multiple simultaneous searches, use multiple network service browsers.

A network service browser performs all searches asynchronously using the current run loop to execute the search in the background. Results from a search are returned through the associated delegate object, which your client application must provide. Searching proceeds in the background until the object receives a [`stop()`](netservicebrowser/stop().md) message.

To use an `NSNetServiceBrowser` object to search for services, allocate it, initialize it, and assign a delegate. (If you wish, you can also use the [`schedule(in:forMode:)`](netservicebrowser/schedule(in_formode_)~49b145.md) and [`remove(from:forMode:)`](netservicebrowser/remove(from_formode_)~0223a3.md) methods to execute searches on a run loop other than the current one.) Once your object is ready, you begin by gathering the list of accessible domains using either the [`searchForRegistrationDomains()`](netservicebrowser/searchforregistrationdomains().md) or [`searchForBrowsableDomains()`](netservicebrowser/searchforbrowsabledomains().md) methods. From the list of returned domains, you can pick one and use the [`searchForServices(ofType:inDomain:)`](netservicebrowser/searchforservices(oftype_indomain_)~e3bccc.md) method to search for services in that domain.

The `NSNetServiceBrowser` class provides two ways to search for domains. In most cases, your client should use the [`searchForRegistrationDomains()`](netservicebrowser/searchforregistrationdomains().md) method to search only for local domains to which the host machine has registration authority. This is the preferred method for accessing domains as it guarantees that the host machine can connect to services in the returned domains. Access to domains outside this list may be more limited.

## Topics

### Creating Network Service Browsers

- [`init()`](netservicebrowser/init().md) — Initializes an allocated [`NetServiceBrowser`](netservicebrowser.md) object. *(deprecated)*

### Configuring Network Service Browsers

- [`delegate`](netservicebrowser/delegate.md) — The delegate object for this instance. *(deprecated)*
- [`includesPeerToPeer`](netservicebrowser/includespeertopeer.md) — Whether to browse over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*

### Using Network Service Browsers

- [`searchForBrowsableDomains()`](netservicebrowser/searchforbrowsabledomains().md) — Initiates a search for domains visible to the host. This method returns immediately. *(deprecated)*
- [`searchForRegistrationDomains()`](netservicebrowser/searchforregistrationdomains().md) — Initiates a search for domains in which the host may register services. *(deprecated)*
- [`searchForServices(ofType:inDomain:)`](netservicebrowser/searchforservices(oftype_indomain_)~e3bccc.md) — Starts a search for services of a particular type within a specific domain. *(deprecated)*
- [`stop()`](netservicebrowser/stop().md) — Halts a currently running search or resolution. *(deprecated)*

### Managing Run Loops

- [`schedule(in:forMode:)`](netservicebrowser/schedule(in_formode_)~49b145.md) — Adds the receiver to the specified run loop. *(deprecated)*
- [`remove(from:forMode:)`](netservicebrowser/remove(from_formode_)~0223a3.md) — Removes the receiver from the specified run loop. *(deprecated)*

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

### Service Discovery

- [`NetServiceBrowserDelegate`](netservicebrowserdelegate.md) — The interface a net service browser uses to inform a delegate about the state of service discovery.
