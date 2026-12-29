use v5.42;

my (%count, $total);
while (my $line = <STDIN>) {
    for my $word (split /[^a-z]+/, lc $line) {
        next if $word eq '';
        $count{$word}++;
        $total++;
    }
}
say "$total words, ", scalar(keys %count), " different";
my @words = sort { $count{$b} <=> $count{$a} || $a cmp $b } keys %count;
printf "%4d %s\n", $count{$_}, $_ for @words[0 .. 9];
