use v5.42;

my $limit = 1000;
my @prime = (1) x ($limit + 1);
@prime[0, 1] = (0, 0);
for (my $i = 2; $i * $i <= $limit; $i++) {
    next unless $prime[$i];
    for (my $j = $i * $i; $j <= $limit; $j += $i) {
        $prime[$j] = 0;
    }
}
my @found = grep { $prime[$_] } 0 .. $limit;
say scalar(@found), " primes";
say "@found[0 .. 9]";
say "@found[-5 .. -1]";
say scalar(grep { $_ + 2 <= $limit && $prime[$_ + 2] } @found), " pairs two apart";
