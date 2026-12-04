---
title: "HTTPCookieStorage"
path: /documentation/foundation/httpcookiestorage
url: https://developer.apple.com/documentation/foundation/httpcookiestorage
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPCookieStorage

*Class*

A container that manages the storage of cookies.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HTTPCookieStorage
```

## Overview

Each stored cookie is represented by an instance of the [`HTTPCookie`](httpcookie.md) class.

### Sharing cookie storage

The persistent cookie storage returned by [`shared`](httpcookiestorage/shared.md) may be available to app extensions or other apps, subject to the following guidelines:

- iOS — Each app and app extension has a unique data container, meaning  they have separate cookie stores. You can obtain a common cookie storage by using the [`sharedCookieStorage(forGroupContainerIdentifier:)`](httpcookiestorage/sharedcookiestorage(forgroupcontaineridentifier_)~aaed22.md) method.
- macOS (non-sandboxed) — As of macOS 10.11, each app has its own cookie storage. Prior to macOS 10.11, a common cookie store is shared among the user’s apps.
- macOS (sandboxed) — Same as iOS.
- [`UIWebView`](../uikit/uiwebview.md) — `UIWebView` instances within an app inherit the parent app’s shared cookie storage.
- [`WKWebView`](../webkit/wkwebview.md) — Each `WKWebView` instance has its own cookie storage. See the [`WKHTTPCookieStore`](../webkit/wkhttpcookiestore.md) class for more information.

Session cookies (where the cookie object’s [`isSessionOnly`](httpcookie/issessiononly.md) property is [`true`](../swift/true.md)) are local to a single process and are not shared.

> **Note**
>
>  In cases where a cookie storage is shared between processes, changes made to the cookie accept policy affect all currently running apps using the cookie storage.

### Subclassing notes

The [`HTTPCookieStorage`](httpcookiestorage.md) class is usable as-is, but you can subclass it. For example, you can override the storage methods like [`storeCookies(_:for:)`](httpcookiestorage/storecookies(__for_)~b988bf.md), [`getCookiesFor(_:completionHandler:)`](httpcookiestorage/getcookiesfor(__completionhandler_)~3b3d64.md) to screen which cookies are stored, or reimplement the storage mechanism for security or other reasons.

When overriding methods of this class, be aware that methods that take a `task` parameter are preferred by the system to equivalent methods that do not. Therefore, you should override the task-based methods when subclassing, as follows:

- Retrieving cookies — Override [`getCookiesFor(_:completionHandler:)`](httpcookiestorage/getcookiesfor(__completionhandler_)~3b3d64.md), instead of or in addition to [`cookies(for:)`](httpcookiestorage/cookies(for_)~55dbad.md).
- Adding cookies — Override [`storeCookies(_:for:)`](httpcookiestorage/storecookies(__for_)~b988bf.md), instead of or in addition to [`setCookies(_:for:mainDocumentURL:)`](httpcookiestorage/setcookies(__for_maindocumenturl_)~dd0ae8.md).

## Topics

### Getting the shared cookie storage object

- [`shared`](httpcookiestorage/shared.md) — The shared cookie storage instance.
- [`sharedCookieStorage(forGroupContainerIdentifier:)`](httpcookiestorage/sharedcookiestorage(forgroupcontaineridentifier_)~aaed22.md) — Returns the cookie storage instance for the container associated with the specified app group identifier.

### Getting and setting the cookie accept policy

- [`cookieAcceptPolicy`](httpcookiestorage/cookieacceptpolicy.md) — The cookie storage’s cookie accept policy.
- [`HTTPCookie.AcceptPolicy`](httpcookie/acceptpolicy.md) — Cookie acceptance policies implemented by the [`HTTPCookieStorage`](httpcookiestorage.md) class.

### Adding and removing cookies

- [`removeCookies(since:)`](httpcookiestorage/removecookies(since_)~74d732.md) — Removes cookies that were stored after a given date.
- [`deleteCookie(_:)`](httpcookiestorage/deletecookie(__)~567be3.md) — Deletes the specified cookie from the cookie storage.
- [`setCookie(_:)`](httpcookiestorage/setcookie(__)~7e9cb5.md) — Stores a specified cookie in the cookie storage if the cookie accept policy permits.
- [`setCookies(_:for:mainDocumentURL:)`](httpcookiestorage/setcookies(__for_maindocumenturl_)~dd0ae8.md) — Adds an array of cookies to the cookie storage if the storage’s cookie acceptance policy permits.
- [`storeCookies(_:for:)`](httpcookiestorage/storecookies(__for_)~b988bf.md) — Stores an array of cookies in the cookie storage, on behalf of the provided task, if the cookie accept policy permits.

### Retrieving cookies

- [`cookies`](httpcookiestorage/cookies.md) — The cookie storage’s cookies.
- [`getCookiesFor(_:completionHandler:)`](httpcookiestorage/getcookiesfor(__completionhandler_)~3b3d64.md) — Fetches cookies relevant to the specified task and passes them to the completion handler.
- [`cookies(for:)`](httpcookiestorage/cookies(for_)~55dbad.md) — Returns all the cookie storage’s cookies that are sent to a specified URL.
- [`sortedCookies(using:)`](httpcookiestorage/sortedcookies(using_)~8ced2f.md) — Returns all of the cookie storage’s cookies, sorted according to a given set of sort descriptors.

### Tracking cookie storage changes

- [`NSHTTPCookieManagerCookiesChanged`](nsnotification/name-swift.struct/nshttpcookiemanagercookieschanged.md) — A notification posted when the cookies stored in the cookie storage have changed.
- [`HTTPCookieStorage.CookiesChangedMessage`](httpcookiestorage/cookieschangedmessage.md) — A message a cookie storage instance sends when its cookies change.
- [`NSHTTPCookieManagerAcceptPolicyChanged`](nsnotification/name-swift.struct/nshttpcookiemanageracceptpolicychanged.md) — A notification posted when the acceptance policy of the cookie storage has changed. *(deprecated)*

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

### Cookies

- [`HTTPCookie`](httpcookie.md) — A representation of an HTTP cookie.
