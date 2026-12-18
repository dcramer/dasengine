// What the keeper of the station says, and what there is to do.
task 1 first-load "Ground under the feet"
  step "Fly down to Cinder, drill, and bring the keeper 10 stones"
    count stone-given 10
  then stronger-jets

task 2 storm-light "A light in the storm"
  after first-load
  step "Make a storm lantern at the keeper's bench. It takes ore, and a log from the green world"
    count lantern-made 1
  step "Bring it to the keeper"
    count lantern-given 1
  then stronger-arms

talk 1 keeper
  part start "Keep your helmet on. What is it?" feels anger 0.25
    answer "Is there anything to do?" if can first-load to stones
    answer "I have your stones." if on first-load if has stone 10 to thanks do hand-over stone 10
    answer "Anything else?" if can storm-light to storm
    answer "Here is the lantern." if on storm-light if has lantern 1 if told storm-light 1 to light do hand-over lantern 1
    answer "What is this place?" to place
    answer "Goodbye."
  part stones "Nobody has brought up a piece of Cinder yet. Take the skiff and your drill, and bring me ten stones. I will open the valves of your jets for it." feels sorrow 0.2
    answer "I will." do start first-load
    answer "Not now."
  part thanks "Real ground. Your jets push twice as hard now. Mind the ceiling." feels joy 0.9
    answer "Thank you."
  part storm "It rains on Moss, and nobody finds the way back. Make me a storm lantern. My bench is behind me." feels sorrow 0.8 fear 0.2
    answer "I will." do start storm-light
    answer "Not now."
  part light "That will burn through any weather. Take these straps, and you carry twice as much." feels joy 0.8
    answer "Thank you."
  part place "The last deck before the rocks. The rest you can build yourself." feels sorrow 0.5 joy 0.2
    answer "Show me around." do show-around
    answer "One more thing." to start
    answer "Goodbye."
