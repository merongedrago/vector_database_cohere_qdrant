# Meron_Gedrago_mini_project_5

## Structure for this project 

```
├── Cargo.lock
├── Cargo.toml
├── Dockerfile
├── Makefile
├── README.md
├── build.rs
├── colors.jsonl
├── config.save
├── src
├── target
└── visuals


```
## [Link to API](https://rrqhs4d2ed.execute-api.us-east-1.amazonaws.com/test_stage_1/mg_resource) 

## [Link to Youtube Video](https://youtu.be/hFEYQHfzwho)

## Purpose of the project 

This project covers few things below:
1. Creating a vector database from a jsonl file using qdrant and creating a lambda function to pull insight with Cohere 
2. Creating an API with the lambda function and testing it locally
3. Pushing the docker image to AWS ecr then creating a lambda function API using that image 

## Steps taken 

1. **Creating the vector database:** I used a jsonl file that has colors and descriptions of the colors. 


![Image1](visuals/qdrant_formation.png)
![Image2](visuals/qdrant_graph.png)


2. **Creating lambda function and API:** I then created a lambda function using Cohere that would take an input and return the two closest colors to the user. I then created and tested this lambda function on AWS. 


3. **Create docker image:** I created docker image and tested locally to make sure it worked  

![Image3](visuals/local_docker.png)

![Image4](visuals/test_with_local_docker.png)


3. **Pusing the image to ecr:** I then pushed the docker image to ecr by following the instructions from AWS. 

![Image5](visuals/pusing_to_ecr_instructions.png)
![Image10](visuals/pushing_docker_to ecr.png)
![Image6](visuals/pushing_to_ecr_successfully.png)


4. **Creating a lambda function using the ecr image:** I then created a new lambda function using the image i pushed to ecr. I connected it to an API. 

![Image7](visuals/ecr_image_connection.png)
![Image8](visuals/creating_API.png)

5. **Testing if API works:** I used postman to check that the API that I created using ecr image worked. 

![Image9](visuals/working_API.png)



# References 

1. https://sebi.io/posts/2024-05-02-guide-cross-compiling-rust-from-macos-to-raspberry-pi-2024-apple-silicon/
2. https://docs.aws.amazon.com/AmazonECR/latest/userguide/repository-create.html
3. https://gitlab.com/jeremymtan/jeremy-tan-ids-721-individual-2