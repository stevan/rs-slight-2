use v5.42;

my (%status, %hits, %sent);
my ($requests, $other) = (0, 0);
while (my $line = <STDIN>) {
    chomp $line;
    if ($line =~ /^\S+ \S+ \S+ \[[^\]]*\] "\S+ (\S+) [^"]*" (\d+) (\d+|-)$/) {
        my ($path, $code, $size) = ($1, $2, $3);
        $requests++;
        $status{$code}++;
        $hits{$path}++;
        $sent{$path} += $size eq '-' ? 0 : $size;
    }
    else {
        $other++;
    }
}
say "$requests requests, $other not understood";
say "$_: $status{$_}" for sort keys %status;
for my $path (sort { $hits{$b} <=> $hits{$a} || $a cmp $b } keys %hits) {
    printf "%-14s%3d%8d\n", $path, $hits{$path}, $sent{$path};
}
