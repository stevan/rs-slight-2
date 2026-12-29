use v5.42;

my %apply = (
    '+' => sub ($x, $y) { $x + $y },
    '-' => sub ($x, $y) { $x - $y },
    '*' => sub ($x, $y) { $x * $y },
    '/' => sub ($x, $y) { die "division by zero\n" if $y == 0; int($x / $y) },
);

sub evaluate ($text) {
    my @stack;
    for my $word (split ' ', $text) {
        if ($word =~ /^-?\d+$/) {
            push @stack, $word;
            next;
        }
        my $code = $apply{$word} or die "unknown word $word\n";
        die "not enough numbers\n" if @stack < 2;
        my $y = pop @stack;
        my $x = pop @stack;
        push @stack, $code->($x, $y);
    }
    die "too many numbers\n" if @stack != 1;
    return $stack[0];
}

while (my $line = <STDIN>) {
    chomp $line;
    try {
        say "$line = ", evaluate($line);
    }
    catch ($e) {
        print "$line = error: $e";
    }
}
