---
title: "Core Foundation"
path: /documentation/corefoundation
url: https://developer.apple.com/documentation/corefoundation
kind: module
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Core Foundation

*Framework*

Access low-level functions, primitive data types, and various collection types that are bridged seamlessly with the Foundation framework.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

## Overview

Core Foundation is a framework that provides fundamental software services useful to application services, application environments, and to applications themselves. Core Foundation also provides abstractions for common data types, facilitates internationalization with Unicode string storage, and offers a suite of utilities such as plug-in support, XML property lists, URL resource access, and preferences.

For more about Core Foundation, see [Core Foundation Design Concepts](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/CFDesignConcepts.html#//apple_ref/doc/uid/10000122i).

## Topics

### Utilities

- [Base Utilities](corefoundation/base-utilities.md)
- [Byte-Order Utilities](corefoundation/byte-order-utilities.md)
- [Core Foundation URL Access Utilities](corefoundation/core-foundation-url-access-utilities.md)
- [Preferences Utilities](corefoundation/preferences-utilities.md)
- [Socket Name Server Utilities](corefoundation/socket-name-server-utilities.md)
- [Time Utilities](corefoundation/time-utilities.md)

### Opaque Types

- [`CFAllocator`](corefoundation/cfallocator.md)
- [`CFArray`](corefoundation/cfarray.md)
- [`CFAttributedString`](corefoundation/cfattributedstring.md)
- [`CFBag`](corefoundation/cfbag.md)
- [`CFBinaryHeap`](corefoundation/cfbinaryheap.md)
- [`CFBitVector`](corefoundation/cfbitvector.md)
- [`CFBoolean`](corefoundation/cfboolean.md)
- [`CFBundle`](corefoundation/cfbundle.md)
- [`CFCalendar`](corefoundation/cfcalendar.md)
- [`CFCharacterSet`](corefoundation/cfcharacterset.md)
- [`CFData`](corefoundation/cfdata.md)
- [`CFDate`](corefoundation/cfdate.md)
- [`CFDateFormatter`](corefoundation/cfdateformatter.md)
- [`CFDictionary`](corefoundation/cfdictionary.md)
- [`CFError`](corefoundation/cferror.md)
- [`CFFileDescriptor`](corefoundation/cffiledescriptor.md)
- [`CFFileSecurity`](corefoundation/cffilesecurity.md) — Encapsulates a file system object’s security information in a Core Foundation object.
- [`CFLocale`](corefoundation/cflocale.md)
- [`CFMachPort`](corefoundation/cfmachport.md)
- [`CFMessagePort`](corefoundation/cfmessageport.md)
- [`CFMutableArray`](corefoundation/cfmutablearray.md)
- [`CFMutableAttributedString`](corefoundation/cfmutableattributedstring.md)
- [`CFMutableBag`](corefoundation/cfmutablebag.md)
- [`CFMutableBitVector`](corefoundation/cfmutablebitvector.md)
- [`CFMutableCharacterSet`](corefoundation/cfmutablecharacterset.md)
- [`CFMutableData`](corefoundation/cfmutabledata.md)
- [`CFMutableDictionary`](corefoundation/cfmutabledictionary.md)
- [`CFMutableSet`](corefoundation/cfmutableset.md)
- [`CFMutableString`](corefoundation/cfmutablestring.md)
- [`CFNotificationCenter`](corefoundation/cfnotificationcenter.md)
- [`CFNull`](corefoundation/cfnull.md)
- [`CFNumber`](corefoundation/cfnumber.md)
- [`CFNumberFormatter`](corefoundation/cfnumberformatter.md)
- [`CFPlugIn`](corefoundation/cfplugin.md)
- [`CFPlugInInstance`](corefoundation/cfplugininstance.md)
- [`CFPropertyList`](corefoundation/cfpropertylist.md)
- [`CFReadStream`](corefoundation/cfreadstream.md)
- [`CFRunLoop`](corefoundation/cfrunloop.md)
- [`CFRunLoopObserver`](corefoundation/cfrunloopobserver.md)
- [`CFRunLoopSource`](corefoundation/cfrunloopsource.md)
- [`CFRunLoopTimer`](corefoundation/cfrunlooptimer.md)
- [`CFSet`](corefoundation/cfset.md)
- [`CFSocket`](corefoundation/cfsocket.md)
- [`CFString`](corefoundation/cfstring.md)
- [`CFStringTokenizer`](corefoundation/cfstringtokenizer.md)
- [`CFTimeZone`](corefoundation/cftimezone.md)
- [`CFTree`](corefoundation/cftree.md)
- [`CFURL`](corefoundation/cfurl.md)
- [`CFUserNotification`](corefoundation/cfusernotification.md)
- [`CFURLEnumerator`](corefoundation/cfurlenumerator.md) — A reference to a `CFURLEnumerator` object.
- [`CFUUID`](corefoundation/cfuuid.md)
- [`CFWriteStream`](corefoundation/cfwritestream.md)
- [`CFXMLNode`](corefoundation/cfxmlnode.md)
- [`CFXMLParser`](corefoundation/cfxmlparser.md)
- [`CFXMLTree`](corefoundation/cfxmltree.md)

### Reference

- [CFStream](corefoundation/cfstream.md)
- [Core Foundation Structures](corefoundation/core-foundation-structures.md)
- [Core Foundation Enumerations](corefoundation/core-foundation-enumerations.md)
- [Core Foundation Constants](corefoundation/core-foundation-constants.md)
- [Core Foundation Functions](corefoundation/core-foundation-functions.md)
- [Core Foundation Data Types](corefoundation/core-foundation-data-types.md)
- [Core Foundation Macros](corefoundation/corefoundation-macros.md)

### Variables

- [`kCFURLUbiquitousItemIsSyncPausedKey`](corefoundation/kcfurlubiquitousitemissyncpausedkey.md)
- [`kCFURLUbiquitousItemSupportedSyncControlsKey`](corefoundation/kcfurlubiquitousitemsupportedsynccontrolskey.md)

### Functions

- [`CFAttributedStringGetStatisticalWritingDirections(_:_:_:_:_:)`](corefoundation/cfattributedstringgetstatisticalwritingdirections(__________)~c07c9e.md)
