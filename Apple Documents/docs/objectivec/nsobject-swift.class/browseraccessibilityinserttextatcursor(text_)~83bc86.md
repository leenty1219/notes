---
title: "browserAccessibilityInsertTextAtCursor(text:)"
path: /documentation/objectivec/nsobject-swift.class/browseraccessibilityinserttextatcursor(text:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/browseraccessibilityinserttextatcursor(text:)
kind: method
module: Objective-C Runtime
platforms: "iOS 18.0+, iPadOS 18.0+, macOS, tvOS 18.0+, visionOS 2.0+"
---

# browserAccessibilityInsertTextAtCursor(text:)

*Instance Method*

Inserts text into the element at the current cursor position.

**Availability:** iOS 18.0+, iPadOS 18.0+, macOS, tvOS 18.0+, visionOS 2.0+

```swift
func browserAccessibilityInsertTextAtCursor(text: String)
```

## Parameters

- `text`: The text to insert.

## See Also

### Improving browser accessibility

- [`browserAccessibilityAttributedValue(in:)`](browseraccessibilityattributedvalue(in_)~64ac33.md) — Returns the value for this element within the given range, as an attributed string.
- [`browserAccessibilityDeleteTextAtCursor(numberOfCharacters:)`](browseraccessibilitydeletetextatcursor(numberofcharacters_)~dafda4.md) — Deletes text from the element at the current cursor position.
- [`browserAccessibilitySelectedTextRange()`](browseraccessibilityselectedtextrange().md) — Returns the range of selected text in the element.
- [`browserAccessibilitySetSelectedTextRange(_:)`](browseraccessibilitysetselectedtextrange(__)~92f637.md) — Updates the element’s selected text.
- [`browserAccessibilityValue(in:)`](browseraccessibilityvalue(in_)~a034ef.md) — Returns this element’s value in the given range.
- [`browserAccessibilityContainerType`](browseraccessibilitycontainertype.md) — The kind of container that contains this element.
- [`browserAccessibilityCurrentStatus`](browseraccessibilitycurrentstatus.md) — A string that’s the element’s value for aria-current.
- [`browserAccessibilityHasDOMFocus`](browseraccessibilityhasdomfocus.md) — A Boolean value that indicates whether the element has native focus in the browser Document Object Model.
- [`browserAccessibilityIsRequired`](browseraccessibilityisrequired.md) — A Boolean value that’s the element’s value for aria-required.
- [`browserAccessibilityPressedState`](browseraccessibilitypressedstate.md) — The element’s value for aria-pressed.
- [`browserAccessibilityRoleDescription`](browseraccessibilityroledescription.md) — A string that describes the element’s role for assistive technologies.
- [`browserAccessibilitySortDirection`](browseraccessibilitysortdirection.md) — A string that’s the element’s value for aria-sort.
