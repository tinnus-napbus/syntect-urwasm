/-  syntect
/+  wasm=wasm-lia
/*  syntect-wasm  %wasm  /lib/syntect/syntect/wasm
::
=/  header-length=@ud  24
=/  style-length=@ud  20
=/  range-length=@ud  12
=/  abi-version=@ud  1
=/  maximum-output-length=@ud  16.777.216
|%
++  highlight
  |=  [language=@t source=@t]
  (highlight-with syntect-wasm language source)
::
++  highlight-many
  |=  requests=(list [language=@t source=@t])
  (highlight-many-with syntect-wasm requests)
::
++  highlight-with
  |=  [module=octs language=@t source=@t]
  ^-  result:syntect
  %-  yield-need:wasm  =<  -
  %^  (run-once:wasm result:syntect vase)
    [module *vase^~]
  %syntect
  (highlight-form language source)
::
++  highlight-many-with
  |=  [module=octs requests=(list [language=@t source=@t])]
  ^-  (list result:syntect)
  %-  yield-need:wasm  =<  -
  %^  (run-once:wasm (list result:syntect) vase)
    [module *vase^~]
  %syntect
  (highlight-many-form requests)
::
++  highlight-many-form
  |=  requests=(list [language=@t source=@t])
  =/  m  (script:lia-sur:wasm (list result:syntect) vase)
  ?~  requests  (return:m ~)
  ;<  result=result:syntect  try:m
    (highlight-form language.i.requests source.i.requests)
  ;<  results=(list result:syntect)  try:m
    $(requests t.requests)
  (return:m [result results])
::
++  highlight-form
  |=  [language=@t source=@t]
  =/  m  (script:lia-sur:wasm result:syntect vase)
  =/  arr  (arrows:wasm vase)
  =,  arr
  ;<  actual-abi-version=@ud  try:m  (call-1 'abi_version' ~)
  ?.  =(abi-version actual-abi-version)
    (return:m [%| [%abi-version-mismatch abi-version actual-abi-version]])
  =/  language-length=@ud  (met 3 language)
  =/  source-length=@ud  (met 3 source)
  ;<  language-pointer=@  try:m  (call-1 'alloc' language-length ~)
  ;<  *                   try:m  (memwrite language-pointer language-length language)
  ;<  source-pointer=@    try:m  (call-1 'alloc' source-length ~)
  ;<  *                   try:m  (memwrite source-pointer source-length source)
  ;<  packed=@  try:m
    (call-1 'highlight' language-pointer language-length source-pointer source-length ~)
  =/  output-pointer=@  (mod packed (bex 32))
  =/  output-length=@ud  (div packed (bex 32))
  ?:  (gth output-length maximum-output-length)
    ;<  *  try:m  (call 'dealloc' language-pointer language-length ~)
    ;<  *  try:m  (call 'dealloc' source-pointer source-length ~)
    ;<  *  try:m  (call 'dealloc' output-pointer output-length ~)
    (return:m [%| [%output-too-large maximum-output-length output-length]])
  ;<  response=octs  try:m  (memread output-pointer output-length)
  ;<  *  try:m  (call 'dealloc' language-pointer language-length ~)
  ;<  *  try:m  (call 'dealloc' source-pointer source-length ~)
  ;<  *  try:m  (call 'dealloc' output-pointer output-length ~)
  (return:m (decode response))
::
++  apply
  |=  [source=@t highlighted=highlighted:syntect]
  ^-  apply-result:syntect
  ?.  ?=(%ok -.status.highlighted)
    [%| [%highlight-failed status.highlighted]]
  =/  actual-length=@ud  (met 3 source)
  ?.  =(actual-length source-length.highlighted)
    [%| [%source-length-mismatch source-length.highlighted actual-length]]
  =/  style-count=@ud  (lent styles.highlighted)
  =/  ranges=(list range:syntect)  ranges.highlighted
  =/  index=@ud  0
  =/  expected-start=@ud  0
  =/  strings=(list tagged-string:syntect)  ~
  |-
  ?~  ranges
    ?.  =(expected-start actual-length)
      [%| [%incomplete-coverage actual-length expected-start]]
    [%& [styles.highlighted (flop strings)]]
  =/  range=range:syntect  i.ranges
  ?:  ?|  (gte start.range end.range)
          (gth end.range actual-length)
      ==
    [%| [%invalid-range index start.range end.range actual-length]]
  ?:  (gte style-index.range style-count)
    [%| [%invalid-style-index index style-index.range style-count]]
  ?.  =(start.range expected-start)
    [%| [%noncontiguous-range index expected-start start.range]]
  =/  text=@t
    `@t`(word start.range (sub end.range start.range) source)
  %=  $
    ranges          t.ranges
    index           +(index)
    expected-start  end.range
    strings         [[style-index.range text] strings]
  ==
::
::  Primary rendering interface.  Validates the highlighter output before
::  converting it to manx.
++  apply-manx
  |=  [source=@t highlighted=highlighted:syntect]
  ^-  manx-result:syntect
  =/  apply-result=apply-result:syntect
    (apply source highlighted)
  ?.  ?=(%& -.apply-result)
    [%| p.apply-result]
  [%& (to-manx p.apply-result)]
::
++  plain-manx
  |=  source=@t
  ^-  manx
  ;pre(class (weld "syntect " (style-to-classes default-style)))
    ;code: {(trip source)}
  ==
::
++  default-style
  ^-  style:syntect
  :*  [[76 79 105 255] [239 241 245 255] [%.n %.n %.n]]
      [[205 214 244 255] [30 30 46 255] [%.n %.n %.n]]
  ==
::
++  to-manx
  |=  styled=styled-source:syntect
  ^-  manx
  =/  styles-by-index=(map @ud style:syntect)
    (index-styles styles.styled)
  =/  class=tape
    ?~  styles.styled  "syntect"
    (weld "syntect " (style-to-classes i.styles.styled))
  ;pre(class class)
    ;code
      ;*  %+  turn  strings.styled
          |=  string=tagged-string:syntect
          (tagged-string-to-manx string styles-by-index)
    ==
  ==
::
++  tagged-string-to-manx
  |=  [string=tagged-string:syntect styles=(map @ud style:syntect)]
  ^-  manx
  =/  style=style:syntect  (~(got by styles) style-index.string)
  =/  default=style:syntect  (~(got by styles) 0)
  =/  classes=tape  (style-to-overrides style default)
  ?:  =(classes "")
    [[%$ [%$ (trip text.string)] ~] ~]
  ;span(class classes): {(trip text.string)}
::
++  index-styles
  |=  styles=(list style:syntect)
  ^-  (map @ud style:syntect)
  =/  index=@ud  0
  =/  styles-by-index=(map @ud style:syntect)  ~
  |-
  ?~  styles  styles-by-index
  %=  $
    styles           t.styles
    index            +(index)
    styles-by-index  (~(put by styles-by-index) index i.styles)
  ==
::
++  style-to-classes
  |=  style=style:syntect
  ^-  tape
  =/  light-font=@ud  (font-to-bits font.light.style)
  =/  dark-font=@ud  (font-to-bits font.dark.style)
  "syntect-l-fg-{(color-to-class foreground.light.style)} ".
  "syntect-l-bg-{(color-to-class background.light.style)} ".
  "syntect-l-fs-{(trip (scot %ud light-font))} ".
  "syntect-d-fg-{(color-to-class foreground.dark.style)} ".
  "syntect-d-bg-{(color-to-class background.dark.style)} ".
  "syntect-d-fs-{(trip (scot %ud dark-font))}"
::
++  style-to-overrides
  |=  [style=style:syntect default=style:syntect]
  ^-  tape
  =/  classes=tape  ""
  =.  classes
    ?:  =(foreground.light.style foreground.light.default)  classes
    (append-class classes "syntect-l-fg-{(color-to-class foreground.light.style)}")
  =.  classes
    ?:  =(background.light.style background.light.default)  classes
    (append-class classes "syntect-l-bg-{(color-to-class background.light.style)}")
  =.  classes
    ?:  =(font.light.style font.light.default)  classes
    (append-class classes "syntect-l-fs-{(trip (scot %ud (font-to-bits font.light.style)))}")
  =.  classes
    ?:  =(foreground.dark.style foreground.dark.default)  classes
    (append-class classes "syntect-d-fg-{(color-to-class foreground.dark.style)}")
  =.  classes
    ?:  =(background.dark.style background.dark.default)  classes
    (append-class classes "syntect-d-bg-{(color-to-class background.dark.style)}")
  ?:  =(font.dark.style font.dark.default)  classes
  (append-class classes "syntect-d-fs-{(trip (scot %ud (font-to-bits font.dark.style)))}")
::
++  append-class
  |=  [classes=tape class=tape]
  ^-  tape
  ?:  =(classes "")  class
  "{classes} {class}"
::
++  color-to-class
  |=  color=color:syntect
  ^-  tape
  "{((x-co:co 2) red.color)}{((x-co:co 2) green.color)}".
  "{((x-co:co 2) blue.color)}{((x-co:co 2) alpha.color)}"
::
++  font-to-bits
  |=  font=font-style:syntect
  ^-  @ud
  =/  bold-bit=@ud
    ?:  bold.font  1
    0
  =/  underline-bit=@ud
    ?:  underline.font  2
    0
  =/  italic-bit=@ud
    ?:  italic.font  4
    0
  (add bold-bit (add underline-bit italic-bit))
::
++  decode
  |=  response=octs
  ^-  result:syntect
  =/  length=@ud  p.response
  =/  data=@  q.response
  ?:  (lth length header-length)
    [%| [%too-short header-length length]]
  =/  magic=@  (word 0 4 data)
  ?.  =('SYN1' magic)
    [%| [%invalid-magic magic]]
  =/  status-code=@ud  (word 4 2 data)
  =/  =status:syntect  (decode-status status-code)
  =/  =flags:syntect  (decode-flags (word 6 2 data))
  =/  source-length=@ud  (word 8 4 data)
  =/  style-count=@ud  (word 12 4 data)
  =/  range-count=@ud  (word 16 4 data)
  =/  name-length=@ud  (word 20 2 data)
  =/  name-remainder=@ud  (mod name-length 4)
  =/  name-padding=@ud
    ?:  =(0 name-remainder)  0
    (sub 4 name-remainder)
  =/  styles-offset=@ud
    (add header-length (add name-length name-padding))
  =/  ranges-offset=@ud
    (add styles-offset (mul style-count style-length))
  =/  expected-length=@ud
    (add ranges-offset (mul range-count range-length))
  ?.  =(length expected-length)
    [%| [%length-mismatch expected-length length]]
  =/  syntax=@t  `@t`(word header-length name-length data)
  =/  styles=(list style:syntect)
    (decode-styles style-count styles-offset data)
  =/  ranges-result=(each (list range:syntect) decode-error:syntect)
    %-  decode-ranges
    :*  range-count
        ranges-offset
        source-length
        style-count
        ?=(%ok -.status)
        data
    ==
  ?.  ?=(%& -.ranges-result)
    [%| p.ranges-result]
  [%& [status flags source-length syntax styles p.ranges-result]]
::
++  decode-status
  |=  code=@ud
  ^-  status:syntect
  ?+    code  [%unknown code]
    %0  [%ok ~]
    %1  [%invalid-language-utf8 ~]
    %2  [%invalid-source-utf8 ~]
    %3  [%language-too-long ~]
    %4  [%source-too-long ~]
    %5  [%highlight-error ~]
  ==
::
++  decode-flags
  |=  bits=@
  ^-  flags:syntect
  :*  !=(0 (dis bits 1))
      !=(0 (dis bits 2))
      !=(0 (dis bits 4))
  ==
::
++  decode-styles
  |=  [count=@ud offset=@ud data=@]
  ^-  (list style:syntect)
  =/  index=@ud  0
  =/  styles=(list style:syntect)  ~
  |-
  ?:  =(index count)  (flop styles)
  =/  style-offset=@ud  (add offset (mul index style-length))
  %=  $
    index  +(index)
    styles  [(decode-style style-offset data) styles]
  ==
::
++  decode-style
  |=  [offset=@ud data=@]
  ^-  style:syntect
  :*  :*  (decode-color offset data)
          (decode-color (add offset 4) data)
          (decode-font (word (add offset 16) 1 data))
      ==
      :*  (decode-color (add offset 8) data)
          (decode-color (add offset 12) data)
          (decode-font (word (add offset 17) 1 data))
      ==
  ==
::
++  decode-color
  |=  [offset=@ud data=@]
  ^-  color:syntect
  :*  (word offset 1 data)
      (word (add offset 1) 1 data)
      (word (add offset 2) 1 data)
      (word (add offset 3) 1 data)
  ==
::
++  decode-font
  |=  bits=@
  ^-  font-style:syntect
  :*  !=(0 (dis bits 1))
      !=(0 (dis bits 2))
      !=(0 (dis bits 4))
  ==
::
++  decode-ranges
  |=  $:  count=@ud
          offset=@ud
          source-length=@ud
          style-count=@ud
          enforce-coverage=?
          data=@
      ==
  ^-  (each (list range:syntect) decode-error:syntect)
  =/  index=@ud  0
  =/  expected-start=@ud  0
  =/  ranges=(list range:syntect)  ~
  |-
  ?:  =(index count)
    ?:  ?&  enforce-coverage
            !=(expected-start source-length)
        ==
      [%| [%incomplete-coverage source-length expected-start]]
    [%& (flop ranges)]
  =/  range-offset=@ud  (add offset (mul index range-length))
  =/  start=@ud  (word range-offset 4 data)
  =/  end=@ud  (word (add range-offset 4) 4 data)
  =/  style-index=@ud  (word (add range-offset 8) 4 data)
  ?:  ?|  (gte start end)
          (gth end source-length)
      ==
    [%| [%invalid-range index start end source-length]]
  ?:  (gte style-index style-count)
    [%| [%invalid-style-index index style-index style-count]]
  ?:  ?&  enforce-coverage
          !=(start expected-start)
      ==
    [%| [%noncontiguous-range index expected-start start]]
  %=  $
    index           +(index)
    expected-start  end
    ranges          [[start end style-index] ranges]
  ==
::
++  word
  |=  [offset=@ud width=@ud data=@]
  (cut 3 [offset width] data)
--
