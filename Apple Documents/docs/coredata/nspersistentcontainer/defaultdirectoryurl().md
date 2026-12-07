---
title: "defaultDirectoryURL()"
path: /documentation/coredata/nspersistentcontainer/defaultdirectoryurl()
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/defaultdirectoryurl()
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# defaultDirectoryURL()

*Type Method*

Returns the location of the directory that contains the persistent stores.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class func defaultDirectoryURL() -> URL
```

## Return Value

An [`NSURL`](../../foundation/nsurl.md) that references the directory in which the persistent store(s) will be located or are currently located.

## Discussion

This method returns a platform-dependent [`NSURL`](../../foundation/nsurl.md) at which the persistent store(s) will be located or are currently located. This method can be overridden in a subclass of [`NSPersistentContainer`](../nspersistentcontainer.md).

## See Also

### Accessing the Default Directory

- [`defaultDirectoryURL`](defaultdirectoryurl-swift.type.property.md) — The location of the directory that contains the persistent stores.
