use v5.42;

my $header = <STDIN>;
my %total;
my $grand = 0;
while (my $line = <STDIN>) {
    chomp $line;
    my ($region, $person, $quarter, $amount) = split /,/, $line;
    $total{$region} += $amount;
    $grand += $amount;
}

sub row ($name, $amount) {
    printf "%-8s%12.2f%7.1f%%\n", $name, $amount, 100 * $amount / $grand;
}

row($_, $total{$_}) for sort { $total{$b} <=> $total{$a} } keys %total;
row('Total', $grand);
