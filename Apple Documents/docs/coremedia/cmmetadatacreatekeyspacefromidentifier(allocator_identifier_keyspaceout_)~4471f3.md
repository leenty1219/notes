---
title: "CMMetadataCreateKeySpaceFromIdentifier(allocator:identifier:keySpaceOut:)"
path: /documentation/coremedia/cmmetadatacreatekeyspacefromidentifier(allocator:identifier:keyspaceout:)
url: https://developer.apple.com/documentation/coremedia/cmmetadatacreatekeyspacefromidentifier(allocator:identifier:keyspaceout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMetadataCreateKeySpaceFromIdentifier(allocator:identifier:keySpaceOut:)

*Function*

Creates a copy of the keyspace by using an identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMetadataCreateKeySpaceFromIdentifier(allocator: CFAllocator?, identifier: CFString, keySpaceOut: UnsafeMutablePointer<CFString?>) -> OSStatus
```

## Parameters

- `allocator`: The allocator to use for creating the identifier.
- `identifier`: The identifier to be inspected.
- `keySpaceOut`: Upon return, a pointer to the keyspace that was used to create the identifier.

## Return Value

If successful, a nonzero result code. See [Metadata Identifier Error Codes](metadata-identifier-errors.md).

## See Also

### Creating Metadata Identifiers

- [`CMMetadataCreateIdentifierForKeyAndKeySpace(allocator:key:keySpace:identifierOut:)`](cmmetadatacreateidentifierforkeyandkeyspace(allocator_key_keyspace_identifierout_)~cef833.md) — Creates a URL-like string identifier that represents a key or keyspace tuple.
- [`CMMetadataCreateKeyFromIdentifier(allocator:identifier:keyOut:)`](cmmetadatacreatekeyfromidentifier(allocator_identifier_keyout_)~ce4ca9.md) — Creates a copy of the key by using an identifier.
- [`CMMetadataCreateKeyFromIdentifierAsCFData(allocator:identifier:keyOut:)`](cmmetadatacreatekeyfromidentifierascfdata(allocator_identifier_keyout_)~9808b6.md) — Creates a copy of the key by using an identifier, and results in a core foundation data object.
