use v5.42;

my %balance = (ann => 100, bob => 50, cy => 0);

sub transfer ($from, $to, $amount) {
    for my $name ($from, $to) {
        die "no account $name\n" unless exists $balance{$name};
    }
    die "the amount must be more than 0\n" if $amount <= 0;
    die "$from has only $balance{$from}\n" if $balance{$from} < $amount;
    $balance{$from} -= $amount;
    $balance{$to} += $amount;
}

while (my $line = <STDIN>) {
    chomp $line;
    try {
        transfer(split ' ', $line);
        say "$line: done";
    }
    catch ($e) {
        print "$line: refused, $e";
    }
}
my $total = 0;
for my $name (sort keys %balance) {
    say "$name $balance{$name}";
    $total += $balance{$name};
}
say "total $total";
