use v5.42;

my $path = 'visits.log';

sub logmsg ($message) {
    open(my $fh, '>>', $path) or die "open: $!";
    print $fh "$message\n";
}

logmsg($_) for ('start', 'work', 'stop');

open(my $in, '<', $path) or die "open: $!";
my $n = 0;
while (my $line = <$in>) {
    $n++;
    print "$n: $line";
}
say "$n lines";
