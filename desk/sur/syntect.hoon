|%
++  color
  $:  red=@ud
      green=@ud
      blue=@ud
      alpha=@ud
  ==
::
++  font-style
  $:  bold=?
      underline=?
      italic=?
  ==
::
++  presentation
  $:  foreground=color
      background=color
      font=font-style
  ==
::
++  style
  $:  light=presentation
      dark=presentation
  ==
::
++  range
  $:  start=@ud
      end=@ud
      style-index=@ud
  ==
::
++  status
  $%  [%unknown code=@ud]
      [%ok ~]
      [%invalid-language-utf8 ~]
      [%invalid-source-utf8 ~]
      [%language-too-long ~]
      [%source-too-long ~]
      [%highlight-error ~]
  ==
::
++  flags
  $:  recognized-language=?
      plain-text-fallback=?
      long-line-skipped=?
  ==
::
++  highlighted
  $:  =status
      =flags
      source-length=@ud
      syntax=@t
      styles=(list style)
      ranges=(list range)
  ==
::
++  tagged-string
  $:  style-index=@ud
      text=@t
  ==
::
++  styled-source
  $:  styles=(list style)
      strings=(list tagged-string)
  ==
::
++  apply-error
  $%  [%highlight-failed =status]
      [%source-length-mismatch expected=@ud actual=@ud]
      $:  %invalid-range
          index=@ud
          start=@ud
          end=@ud
          source-length=@ud
      ==
      $:  %invalid-style-index
          range-index=@ud
          style-index=@ud
          style-count=@ud
      ==
      $:  %noncontiguous-range
          index=@ud
          expected-start=@ud
          actual-start=@ud
      ==
      [%incomplete-coverage expected-end=@ud actual-end=@ud]
  ==
::
++  apply-result  (each styled-source apply-error)
++  manx-result  (each manx apply-error)
::
++  decode-error
  $%  [%too-short minimum=@ud actual=@ud]
      [%abi-version-mismatch expected=@ud actual=@ud]
      [%invalid-magic actual=@ux]
      [%length-mismatch expected=@ud actual=@ud]
      [%output-too-large maximum=@ud actual=@ud]
      $:  %invalid-range
          index=@ud
          start=@ud
          end=@ud
          source-length=@ud
      ==
      $:  %invalid-style-index
          range-index=@ud
          style-index=@ud
          style-count=@ud
      ==
      $:  %noncontiguous-range
          index=@ud
          expected-start=@ud
          actual-start=@ud
      ==
      [%incomplete-coverage expected-end=@ud actual-end=@ud]
  ==
::
++  result  (each highlighted decode-error)
--
