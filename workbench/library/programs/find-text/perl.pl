use v5.42;

my $wanted = $ARGV[0];
my ($n, $found) = (0, 0);
while (my $line = <STDIN>) {
    chomp $line;
    $n++;
    if ($line =~ /\Q$wanted\E/) {
        $found++;
        say "$n:", $-[0] + 1, ": $line";
    }
}
say "$found lines have $wanted";
