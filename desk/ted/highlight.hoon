/-  spider, syntect
/+  highlighter=syntect, strandio
=,  strand=strand:spider
::
^-  thread:spider
|=  argument=vase
=/  m  (strand ,vase)
^-  form:m
=/  [~ language=@t source=@t]  !<([~ @t @t] argument)
(pure:m !>((highlight:highlighter language source)))
