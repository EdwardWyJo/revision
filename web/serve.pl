# Serves a folder on this computer only, for trying the phone app: perl serve.pl folder port
use strict; use IO::Socket::INET; use IO::Select; my ($dir,$port)=@ARGV; $SIG{PIPE}='IGNORE';
my %t=(html=>'text/html; charset=utf-8',js=>'text/javascript',css=>'text/css',wasm=>'application/wasm',webmanifest=>'application/manifest+json',png=>'image/png',svg=>'image/svg+xml',pdf=>'application/pdf');
my $s=IO::Socket::INET->new(LocalAddr=>'127.0.0.1',LocalPort=>$port,Listen=>20,ReuseAddr=>1) or die $!; print "ready on $port\n";
while(my $c=$s->accept){
 # browsers open spare connections and send nothing on them
 if(!IO::Select->new($c)->can_read(0.3)){ close $c; next }
 my $l=<$c>//''; while(my $h=<$c>){last if $h=~/^\r?\n/} my ($p)=$l=~m{^GET /([^ ?]*)}; $p='index.html' if !defined $p||$p eq ''; $p.='index.html' if $p=~m{/$};
 if($p!~/\.\./ && open my $f,'<:raw',"$dir/$p"){ local $/; my $b=<$f>; my ($e)=$p=~/\.(\w+)$/; print $c "HTTP/1.1 200 OK\r\nContent-Type: ".($t{$e//''}//'application/octet-stream')."\r\nContent-Length: ".length($b)."\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",$b } else { print $c "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n" } close $c }
