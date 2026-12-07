---
title: "getPromisedItemResourceValue(_:forKey:)"
path: /documentation/foundation/nsurl/getpromiseditemresourcevalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsurl/getpromiseditemresourcevalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getPromisedItemResourceValue(_:forKey:)

*Instance Method*

Returns the value of the resource property for the specified key.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getPromisedItemResourceValue(_ value: AutoreleasingUnsafeMutablePointer<AnyObject?>, forKey key: URLResourceKey) throws
```

## Parameters

- `value`: The location where the value for the resource property identified by `key` should be stored.
- `key`: The name of one of the URL’s resource properties.

## Discussion

This method behaves identically to [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md), but works on promised items. A promised item is not guaranteed to have its contents in the file system until you use a file coordinator to perform a coordinated read on its URL, which causes the contents to be downloaded or otherwise generated. Promised item URLs are returned by various APIs, including:

- A metadata query using either the [`NSMetadataQueryUbiquitousDataScope`](../nsmetadataqueryubiquitousdatascope.md) or [`NSMetadataQueryUbiquitousDocumentsScope`](../nsmetadataqueryubiquitousdocumentsscope.md) scopes
- The contents of the directory returned by the file manager’s `URLForUbiquitousContainerIdentifier:`
- The URL inside the accessor block of a coordinated read or write operation that used the [`immediatelyAvailableMetadataOnly`](../nsfilecoordinator/readingoptions/immediatelyavailablemetadataonly.md), [`forDeleting`](../nsfilecoordinator/writingoptions/fordeleting.md), [`forMoving`](../nsfilecoordinator/writingoptions/formoving.md), or [`contentIndependentMetadataOnly`](../nsfilecoordinator/writingoptions/contentindependentmetadataonly.md) options

You must use this method instead of `getResourceValue:forKey:error:` for any URLs returned by these methods.

This method works for any resource value that is not tied to the item’s contents. Some keys, like [`contentAccessDateKey`](../urlresourcekey/contentaccessdatekey.md) or [`generationIdentifierKey`](../urlresourcekey/generationidentifierkey.md), do not return valid values. If you use one of these keys, the method returns [`true`](../../swift/true.md), but the value returns `nil`.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.

### Working with Promised Items

- [`checkPromisedItemIsReachableAndReturnError(_:)`](checkpromiseditemisreachableandreturnerror(__)~f3dd8e.md) — Returns whether the promised item can be reached.
- [`promisedItemResourceValues(forKeys:)`](promiseditemresourcevalues(forkeys_)~43aeb7.md) — Returns the resource values for the properties identified by specified array of keys.
