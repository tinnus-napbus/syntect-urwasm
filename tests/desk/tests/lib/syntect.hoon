/-  syntect
/+  highlighter=syntect, *test
::
|%
++  test-highlight-hoon
  =/  result=result:syntect
    (highlight:highlighter 'hoon' '++  greet\0a  |=  name=@t\0a  "hello"\0a')
  ?.  ?=(%& -.result)
    %+  expect-eq
      !>  `@t`'successful highlight'
    !>  `@t`'highlight error'
  %+  expect-eq
    !>  `[@t flags:syntect]`['Hoon' [%.y %.n %.n]]
  !>  `[@t flags:syntect]`[syntax.p.result flags.p.result]
::
++  test-highlight-many
  =/  results=(list result:syntect)
    %+  highlight-many:highlighter
    :~  ['json' '{"answer":true}']
        ['hoon' '++  greet\0a  |=  name=@t\0a  "hello"\0a']
    ==
  =/  json=result:syntect  (snag 0 results)
  =/  hoon=result:syntect  (snag 1 results)
  ?.  ?&  ?=(%& -.json)
          ?=(%& -.hoon)
      ==
    %+  expect-eq
      !>  `@t`'successful highlights'
    !>  `@t`'highlight error'
  %+  expect-eq
    !>  `[[@t flags:syntect] [@t flags:syntect]]`
      [['JSON' [%.y %.n %.n]] ['Hoon' [%.y %.n %.n]]]
  !>  `[[@t flags:syntect] [@t flags:syntect]]`
    [[syntax.p.json flags.p.json] [syntax.p.hoon flags.p.hoon]]
::
++  test-too-short
  %+  expect-eq
    !>  `result:syntect`[%| [%too-short 24 3]]
  !>  (decode:highlighter [3 'abc'])
::
++  test-invalid-magic
  %+  expect-eq
    !>  `result:syntect`[%| [%invalid-magic `@ux`0]]
  !>  (decode:highlighter [24 0])
::
++  test-length-mismatch
  %+  expect-eq
    !>  `result:syntect`[%| [%length-mismatch 24 25]]
  !>  (decode:highlighter [25 'SYN1'])
::
++  test-flag-bits
  %+  expect-eq
    !>  `flags:syntect`[%.y %.n %.y]
  !>  (decode-flags:highlighter 5)
::
++  test-font-bits
  %+  expect-eq
    !>  `font-style:syntect`[%.n %.y %.y]
  !>  (decode-font:highlighter 6)
::
++  test-apply-unicode-byte-ranges
  =/  source=@t  'aé'
  =/  highlighted=highlighted:syntect
    :*  [%ok ~]
        [%.y %.n %.n]
        3
        'Plain Text'
        [blank-style ~]
        ~[[0 1 0] [1 3 0]]
    ==
  =/  expected=apply-result:syntect
    [%& [[blank-style ~] ~[[0 'a'] [0 'é']]]]
  %+  expect-eq
    !>  expected
  !>  (apply:highlighter source highlighted)
::
++  test-apply-source-length-mismatch
  =/  highlighted=highlighted:syntect
    :*  [%ok ~]
        [%.y %.n %.n]
        2
        'Plain Text'
        [blank-style ~]
        ~[[0 2 0]]
    ==
  %+  expect-eq
    !>  `apply-result:syntect`[%| [%source-length-mismatch 2 1]]
  !>  (apply:highlighter 'a' highlighted)
::
++  test-apply-manx-preserves-highlight-failure
  =/  highlighted=highlighted:syntect
    :*  [%source-too-long ~]
        [%.n %.n %.n]
        99
        ''
        ~
        ~
    ==
  %+  expect-eq
    !>  `manx-result:syntect`[%| [%highlight-failed [%source-too-long ~]]]
  !>  (apply-manx:highlighter 'a' highlighted)
::
++  test-color-to-class
  %+  expect-eq
    !>  "0c2238ff"
  !>  (color-to-class:highlighter [12 34 56 255])
::
++  test-font-to-bits
  %+  expect-eq
    !>  `@ud`7
  !>  (font-to-bits:highlighter [%.y %.y %.y])
::
++  test-style-to-classes
  =/  light=presentation:syntect
    [[12 34 56 255] [1 2 3 128] [%.y %.y %.n]]
  =/  dark=presentation:syntect
    [[4 5 6 255] [7 8 9 255] [%.n %.n %.y]]
  %+  expect-eq
    !>  "syntect-l-fg-0c2238ff syntect-l-bg-01020380 syntect-l-fs-3 syntect-d-fg-040506ff syntect-d-bg-070809ff syntect-d-fs-4"
  !>  (style-to-classes:highlighter [light dark])
::
++  test-style-to-overrides
  =/  default-presentation=presentation:syntect
    [[1 2 3 255] [4 5 6 255] [%.n %.n %.n]]
  =/  alternate-light=presentation:syntect
    [[7 8 9 255] [4 5 6 255] [%.n %.n %.n]]
  %+  expect-eq
    !>  "syntect-l-fg-070809ff"
  !>  %+  style-to-overrides:highlighter
        [alternate-light default-presentation]
      [default-presentation default-presentation]
::
++  test-to-manx
  =/  alternate-presentation=presentation:syntect
    [[1 2 3 255] [4 5 6 255] [%.y %.n %.n]]
  =/  alternate-style=style:syntect
    [alternate-presentation alternate-presentation]
  =/  styled=styled-source:syntect
    :*  [blank-style alternate-style ~]
        ~[[1 '<tag>&']]
    ==
  =/  default-classes=tape
    "syntect-l-fg-00000000 syntect-l-bg-00000000 syntect-l-fs-0 ".
    "syntect-d-fg-00000000 syntect-d-bg-00000000 syntect-d-fs-0"
  =/  alternate-classes=tape
    "syntect-l-fg-010203ff syntect-l-bg-040506ff syntect-l-fs-1 ".
    "syntect-d-fg-010203ff syntect-d-bg-040506ff syntect-d-fs-1"
  =/  expected-content=manx
    ;pre(class (weld "syntect " default-classes))
      ;code
        ;span(class alternate-classes): {(trip '<tag>&')}
      ==
    ==
  %+  expect-eq
    !>  expected-content
  !>  (to-manx:highlighter styled)
::
++  test-to-manx-escapes-html
  =/  styled=styled-source:syntect
    :*  [blank-style ~]
        ~[[0 '<tag>&']]
    ==
  =/  classes=tape
    "syntect-l-fg-00000000 syntect-l-bg-00000000 syntect-l-fs-0 ".
    "syntect-d-fg-00000000 syntect-d-bg-00000000 syntect-d-fs-0"
  %+  expect-eq
    !>  "<pre class=\"syntect {classes}\"><code>&lt;tag&gt;&amp;</code></pre>"
  !>  (en-xml:html (to-manx:highlighter styled))
::
++  test-plain-manx
  =/  classes=tape
    "syntect-l-fg-4c4f69ff syntect-l-bg-eff1f5ff syntect-l-fs-0 ".
    "syntect-d-fg-cdd6f4ff syntect-d-bg-1e1e2eff syntect-d-fs-0"
  %+  expect-eq
    !>  "<pre class=\"syntect {classes}\"><code>&lt;tag&gt;&amp;</code></pre>"
  !>  (en-xml:html (plain-manx:highlighter '<tag>&'))
::
++  blank-style
  ^-  style:syntect
  =/  presentation=presentation:syntect
    [[0 0 0 0] [0 0 0 0] [%.n %.n %.n]]
  [presentation presentation]
--
