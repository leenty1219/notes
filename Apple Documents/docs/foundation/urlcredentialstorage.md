---
title: "URLCredentialStorage"
path: /documentation/foundation/urlcredentialstorage
url: https://developer.apple.com/documentation/foundation/urlcredentialstorage
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCredentialStorage

*Class*

The manager of a shared credentials cache.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLCredentialStorage
```

## Overview

The shared cache stores and retrieves instances of [`URLCredential`](urlcredential.md). You can store password-based credentials permanently, based on the [`URLCredential.Persistence`](urlcredential/persistence-swift.enum.md) they were created with. Certificate-based credentials are never stored permanently.

### Subclassing notes

The [`URLCredentialStorage`](urlcredentialstorage.md) class is meant to be used as-is, but you can subclass it if you have specific needs, such as screening which credentials are stored.

When overriding methods of this class, be aware that methods that take a `task` parameter are preferred to equivalent methods that do not. Therefore, you should override the task-based methods when subclassing, as follows:

- Setting credentials — Override [`set(_:for:task:)`](urlcredentialstorage/set(__for_task_)~fc911d.md) instead of or in addition to [`set(_:for:)`](urlcredentialstorage/set(__for_)~906480.md).
- Getting credentials — Override [`getCredentials(for:task:completionHandler:)`](urlcredentialstorage/getcredentials(for_task_completionhandler_)~fcd0f6.md) instead of or in addition to [`credentials(for:)`](urlcredentialstorage/credentials(for_)~fea330.md).
- Removing credentials — Override [`remove(_:for:options:task:)`](urlcredentialstorage/remove(__for_options_task_)~925d66.md) instead of or in addition to [`remove(_:for:options:)`](urlcredentialstorage/remove(__for_options_)~a273b3.md) and [`remove(_:for:)`](urlcredentialstorage/remove(__for_)~22beec.md).
- Setting default credentials — Override [`setDefaultCredential(_:for:task:)`](urlcredentialstorage/setdefaultcredential(__for_task_)~577871.md) instead of or in addition to [`setDefaultCredential(_:for:)`](urlcredentialstorage/setdefaultcredential(__for_)~4700aa.md).
- Getting default credentials — Override [`getDefaultCredential(for:task:completionHandler:)`](urlcredentialstorage/getdefaultcredential(for_task_completionhandler_)~a12da9.md) instead of or in addition to [`defaultCredential(for:)`](urlcredentialstorage/defaultcredential(for_)~4ebe60.md).

## Topics

### Getting the credential storage

- [`shared`](urlcredentialstorage/shared.md) — The shared URL credential storage instance.

### Getting and setting default credentials

- [`defaultCredential(for:)`](urlcredentialstorage/defaultcredential(for_)~4ebe60.md) — Returns the default credential for the specified protection space.
- [`getDefaultCredential(for:task:completionHandler:)`](urlcredentialstorage/getdefaultcredential(for_task_completionhandler_)~a12da9.md) — Gets the default credential for the specified protection space, which is being accessed by the given task, and passes it to the provided completion handler.
- [`setDefaultCredential(_:for:)`](urlcredentialstorage/setdefaultcredential(__for_)~4700aa.md) — Sets the default credential for a specified protection space.
- [`setDefaultCredential(_:for:task:)`](urlcredentialstorage/setdefaultcredential(__for_task_)~577871.md) — Sets the default credential for a given protection space, which is being accessed by the given task.

### Adding and removing credentials

- [`remove(_:for:)`](urlcredentialstorage/remove(__for_)~22beec.md) — Removes the specified credential from the credential storage for the specified protection space.
- [`remove(_:for:options:)`](urlcredentialstorage/remove(__for_options_)~a273b3.md) — Removes the specified credential from the credential storage for the specified protection space using the given options.
- [`remove(_:for:options:task:)`](urlcredentialstorage/remove(__for_options_task_)~925d66.md) — Removes the specified credential from the credential storage for the specified protection space, on behalf of the given task and using the given options.
- [Dictionary key for credential removal options](dictionary-key-for-credential-removal-options.md) — Key used by the options dictionary passed in [`remove(_:for:options:)`](urlcredentialstorage/remove(__for_options_)~a273b3.md).
- [`set(_:for:)`](urlcredentialstorage/set(__for_)~906480.md) — Adds a credential to the credential storage for the specified protection space.
- [`set(_:for:task:)`](urlcredentialstorage/set(__for_task_)~fc911d.md) — Adds a credential to the credential storage for the specified protection space, on behalf of the specified task.

### Retrieving credentials

- [`allCredentials`](urlcredentialstorage/allcredentials.md) — The credentials for all available protection spaces.
- [`credentials(for:)`](urlcredentialstorage/credentials(for_)~fea330.md) — Returns a dictionary containing the credentials for the specified protection space.
- [`getCredentials(for:task:completionHandler:)`](urlcredentialstorage/getcredentials(for_task_completionhandler_)~fcd0f6.md) — Gets a dictionary containing the credentials for the specified protection space, on behalf of the given task, and passes the dictionary to the provided completion handler.

### Tracking credential storage changes

- [`NSURLCredentialStorageChanged`](nsnotification/name-swift.struct/nsurlcredentialstoragechanged.md) — A notification posted when the set of stored credentials changes. *(deprecated)*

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authentication and credentials

- [Handling an authentication challenge](handling-an-authentication-challenge.md) — Respond appropriately when a server demands authentication for a URL request.
- [`URLAuthenticationChallenge`](urlauthenticationchallenge.md) — A challenge from a server requiring authentication from the client.
- [`URLCredential`](urlcredential.md) — `A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.
- [`URLProtectionSpace`](urlprotectionspace.md) — A server or an area on a server, commonly referred to as a realm, that requires authentication.
